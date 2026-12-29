// The whole shell without a compositor. A test does what a hand does, and looks at what's on the screen.

use std::{
    cell::Cell,
    error::Error,
    time::{Duration, Instant},
};

use oblio_settings::Edge;

use super::{
    act::{Event, Key},
    app::App,
};
use crate::{
    action::Action,
    hand::Button,
    icon::Icon,
    notifications::{Choice, End, Heard, Lifetime, Note, Tell},
    picture::{Area, Color},
    surface::{Place, Screen, Shape, View},
    text::{Kind, Text},
    theme::drawn,
    thing::Thing,
    world::{Ask, World},
};

const SCREEN: (i32, i32) = (1000, 600);

/// A screen that only remembers. Like the real one, it says how big something is a moment after it was opened.
#[derive(Default)]
struct Fake {
    open: Vec<(Thing, Place, bool, Option<View>)>,
    /// How many pictures there were.
    drawn: usize,
    /// Everything goes wrong.
    broken: bool,
}

impl Screen for Fake {
    fn open(&mut self, thing: Thing, place: Place) -> Result<Option<(i32, i32)>, Box<dyn Error>> {
        if let Place::Over { thing: under, .. } = place {
            assert!(self.open.iter().any(|(other, ..)| *other == under), "it has to be on something");
        }
        match self.open.iter_mut().find(|(other, ..)| *other == thing) {
            Some((_, before, answered, _)) if before.can_become(&place) => {
                *before = place;
                Ok(place.size(SCREEN).filter(|_| *answered))
            }
            _ => {
                self.close(thing);
                self.open.push((thing, place, false, None));
                Ok(None)
            }
        }
    }

    fn close(&mut self, thing: Thing) {
        self.open.retain(|(other, ..)| *other != thing);
        let is_there = |under: Thing| self.open.iter().any(|(other, ..)| *other == under);
        let hangs =
            self.open.iter().any(|(_, place, ..)| matches!(place, Place::Over { thing, .. } if !is_there(*thing)));
        assert!(!hangs, "a menu went after what it was on");
    }

    fn draw(&mut self, thing: Thing, view: View, _: &mut Text) -> Result<bool, Box<dyn Error>> {
        let (_, place, _, drawn) = self.open.iter_mut().find(|(other, ..)| *other == thing).unwrap();
        assert_eq!(place.size(SCREEN), Some(view.size));
        if self.broken {
            return Err("it's broken".into());
        }
        let new = drawn.as_ref() != Some(&view);
        self.drawn += usize::from(new);
        *drawn = Some(view);
        Ok(new)
    }

    fn view(&self, thing: Thing) -> Option<&View> {
        self.open.iter().find(|(other, ..)| *other == thing)?.3.as_ref()
    }
}

thread_local! {
    /// What time it is for the shell. It only goes on when a test says so.
    static TIME: Cell<Instant> = Cell::new(Instant::now());
}

fn shell() -> App<Fake> {
    let mut shell = App::new(Fake::default(), Box::new(|| TIME.with(Cell::get)));
    settle(&mut shell);
    shell
}

/// The compositor answers, and the shell goes on.
fn settle(shell: &mut App<Fake>) {
    shell.round();
    shell.screen.open.iter_mut().for_each(|(_, _, answered, _)| *answered = true);
    shell.round();
}

fn hear(shell: &mut App<Fake>, events: &[Event]) {
    for event in events {
        shell.hear(*event);
        settle(shell);
    }
}

const LEFT: Button = Button::Left;

fn press(button: Button) -> Event {
    Event::Press { button, number: 1 }
}

const ON_BACKGROUND: Event = Event::Moves(Thing::Background, (300.0, 200.0));

/// With the menu of the background open, and the mouse not on it.
fn with_menu() -> App<Fake> {
    let mut shell = shell();
    hear(&mut shell, &[ON_BACKGROUND]);
    hear(&mut shell, &[press(Button::Right), Event::LetGo(Button::Right)]);
    assert!(shell.screen.view(Thing::Menu).is_some());
    shell
}

/// The mouse on this row of the menu.
fn on_row(shell: &App<Fake>, row: usize) -> Event {
    let area = shell.screen.view(Thing::Menu).unwrap().parts[row].area;
    Event::Moves(Thing::Menu, (f64::from(area.x + 20), f64::from(area.y + 5)))
}

/// Which row of the menu has the accent colour.
fn lit(shell: &App<Fake>) -> Vec<usize> {
    let accent = drawn(shell.settings.theme.accent);
    let has_it = |shape: &Shape| matches!(shape, Shape::Box { color, .. } if *color == accent);
    let rows = shell.screen.view(Thing::Menu).unwrap().parts.iter().enumerate();
    rows.filter(|(_, part)| part.shows.iter().any(|(_, shape)| has_it(shape))).map(|(row, _)| row).collect()
}

#[test]
fn it_starts_with_a_background_a_bar_and_a_dock_and_then_rests() {
    let mut shell = shell();
    let there: Vec<Thing> = shell.screen.open.iter().map(|(thing, ..)| *thing).collect();
    assert_eq!(there, [Thing::Background, Thing::Bar, Thing::Dock]);
    assert_eq!(shell.screen.drawn, 3);
    settle(&mut shell);
    hear(&mut shell, &[ON_BACKGROUND, Event::Moves(Thing::Bar, (5.0, 5.0)), Event::Leaves]);
    assert_eq!(shell.screen.drawn, 3, "nothing looks different, so there's no picture");
}

#[test]
fn whatever_the_settings_say_you_see_at_once() {
    let mut shell = shell();
    shell.settings.theme.surface = oblio_settings::Color(0x123456);
    settle(&mut shell);
    assert_eq!(shell.screen.view(Thing::Dock).unwrap().back, Shape::Fill(Color(0xFF123456)));
    assert_eq!(shell.screen.drawn, 5, "the bar and the dock, and not the background");
    shell.settings.bar.edge = Edge::Left;
    shell.settings.dock.show = false;
    settle(&mut shell);
    assert_eq!(shell.screen.view(Thing::Bar).unwrap().size, (shell.settings.bar.size, SCREEN.1));
    assert!(shell.screen.view(Thing::Dock).is_none());
}

#[test]
fn the_row_under_the_mouse_is_lit_and_the_arrow_keys_can_leave_it() {
    let mut shell = with_menu();
    assert_eq!(lit(&shell), [0; 0]);
    let first = on_row(&shell, 0);
    hear(&mut shell, &[first]);
    assert_eq!(lit(&shell), [0]);
    hear(&mut shell, &[Event::Key(Key::Down), first]);
    assert_eq!(lit(&shell), [1], "the mouse is still on the same row, so the keys keep it");
    // Row 3 is a line.
    hear(&mut shell, &[Event::Key(Key::Down), Event::Key(Key::Down)]);
    assert_eq!(lit(&shell), [4]);
    let third = on_row(&shell, 2);
    hear(&mut shell, &[third]);
    assert_eq!(lit(&shell), [2]);
    hear(&mut shell, &[Event::Leaves]);
    assert_eq!(lit(&shell), [0; 0]);
}

#[test]
fn choosing_closes_the_menu_and_so_does_a_click_next_to_it_or_escape() {
    let (right, left) = (press(Button::Right), press(LEFT));
    for ways in [
        &[right, Event::LetGo(Button::Right)][..],
        &[left, Event::LetGo(LEFT)],
        &[Event::Key(Key::Enter)],
        &[Event::Key(Key::Escape)],
        &[ON_BACKGROUND, left],
        &[Event::Moves(Thing::Dock, (5.0, 5.0)), left],
        &[Event::MenuGone],
    ] {
        let mut shell = with_menu();
        let row = on_row(&shell, 1);
        hear(&mut shell, &[row]);
        hear(&mut shell, ways);
        assert!(shell.screen.view(Thing::Menu).is_none(), "{ways:?}");
    }
}

/// We only ask. The compositor starts the app, so it isn't ours, and it stays when we stop.
#[test]
fn the_terminal_in_the_menu_is_for_the_compositor_to_open() {
    let mut shell = with_menu();
    let view = shell.screen.view(Thing::Menu).unwrap();
    let is_terminal = |(_, shape): &(Area, Shape)| matches!(shape, Shape::Text(text, ..) if text == "Terminal");
    let row = view.parts.iter().position(|part| part.shows.iter().any(is_terminal)).unwrap();
    let at = on_row(&shell, row);
    click(&mut shell, at);
    assert_eq!((&shell.asks[..], shell.screen.view(Thing::Menu)), (&[Ask::OpenTerminalOnDesktop][..], None));
}

#[test]
fn a_button_that_went_down_somewhere_else_chooses_nothing() {
    let mut shell = shell();
    // The menu comes under the mouse while the button is still down.
    hear(&mut shell, &[ON_BACKGROUND, press(Button::Right)]);
    let row = on_row(&shell, 1);
    hear(&mut shell, &[row, Event::LetGo(Button::Right)]);
    assert!(shell.menu.place().is_some());
    // Down on a row, and up next to all of them.
    hear(&mut shell, &[press(LEFT), Event::Moves(Thing::Menu, (1.0, 1.0)), Event::LetGo(LEFT)]);
    assert!(shell.menu.place().is_some());
    // Down on a row, and up on another: that one is it.
    let another = on_row(&shell, 2);
    hear(&mut shell, &[row, press(LEFT), another, Event::LetGo(LEFT)]);
    assert!(!shell.menu.place().is_some());
}

#[test]
fn a_new_menu_is_at_the_new_click_and_nothing_in_it_is_lit() {
    let mut shell = with_menu();
    let row = on_row(&shell, 1);
    hear(
        &mut shell,
        &[row, Event::Moves(Thing::Background, (50.0, 60.0)), Event::Press { button: Button::Right, number: 7 }],
    );
    assert!(matches!(shell.menu.place(), Some(Place::Over { at: (50, 60), click: 7, .. })));
    assert_eq!(lit(&shell), [0; 0]);
}

#[test]
fn a_menu_made_for_another_font_closes_and_other_settings_leave_it_open() {
    let mut shell = with_menu();
    shell.settings.theme.accent = oblio_settings::Color(0x3366FF);
    settle(&mut shell);
    let row = on_row(&shell, 1);
    hear(&mut shell, &[row]);
    assert_eq!(lit(&shell), [1]);
    shell.settings.theme.text_size += 1;
    settle(&mut shell);
    assert!(shell.screen.view(Thing::Menu).is_none());
}

#[test]
fn something_new_under_a_mouse_that_doesnt_move_is_lit_at_once() {
    let mut shell = with_menu();
    let row = on_row(&shell, 1);
    hear(&mut shell, &[Event::Key(Key::Escape), row]);
    let press = shell.hand.last_press().unwrap();
    shell.menu.open(crate::action::WhichMenu::Desktop, press, &mut shell.text);
    settle(&mut shell);
    assert_eq!(lit(&shell), [1]);
}

#[test]
fn a_menu_goes_before_what_its_on() {
    let mut shell = with_menu();
    // The bar has no menu yet, so this one gets one by hand.
    hear(&mut shell, &[Event::Moves(Thing::Bar, (5.0, 5.0)), press(Button::Right)]);
    let press = shell.hand.last_press().unwrap();
    shell.menu.open(crate::action::WhichMenu::Desktop, press, &mut shell.text);
    settle(&mut shell);
    assert!(shell.screen.view(Thing::Menu).is_some());
    shell.settings.bar.show = false;
    // The screen checks the order.
    settle(&mut shell);
    assert_eq!(shell.screen.open.len(), 2);
}

/// With five desktops, and you see the second.
fn with_desktops() -> App<Fake> {
    let mut shell = shell();
    shell.world = World { desktops: 5, on_screen: 2, ..World::default() };
    settle(&mut shell);
    shell
}

/// The mouse on the dot of this desktop.
fn on_dot(shell: &App<Fake>, desktop: usize) -> Event {
    let area = shell.screen.view(Thing::Bar).unwrap().parts[desktop - 1].area;
    Event::Moves(Thing::Bar, (f64::from(area.x + area.width / 2), f64::from(area.y)))
}

fn dot_colors(shell: &App<Fake>) -> Vec<Color> {
    let color = |shape: &Shape| if let Shape::Box { color, .. } = shape { Some(*color) } else { None };
    shell.screen.view(Thing::Bar).unwrap().parts.iter().filter_map(|part| color(&part.shows[0].1)).collect()
}

#[test]
fn a_click_on_a_dot_only_asks_and_it_changes_when_the_compositor_says_so() {
    let mut shell = with_desktops();
    let accent = drawn(shell.settings.theme.accent);
    let seen = |shell: &App<Fake>| dot_colors(shell).iter().position(|color| *color == accent);
    let dot = on_dot(&shell, 4);
    hear(&mut shell, &[dot, press(LEFT)]);
    assert_eq!(shell.asks, []);
    hear(&mut shell, &[Event::LetGo(LEFT)]);
    assert_eq!((&shell.asks[..], seen(&shell)), (&[Ask::GoTo(4)][..], Some(1)));
    shell.world.on_screen = 4;
    settle(&mut shell);
    assert_eq!((dot_colors(&shell).len(), seen(&shell)), (5, Some(3)));
}

#[test]
fn only_a_whole_click_with_the_left_button_goes_to_a_desktop() {
    let mut shell = with_desktops();
    let dot = on_dot(&shell, 4);
    for other in [Button::Right, Button::Other(0x112)] {
        hear(&mut shell, &[dot, press(other), Event::LetGo(other)]);
    }
    hear(&mut shell, &[dot, press(LEFT), Event::Moves(Thing::Bar, (900.0, 5.0)), Event::LetGo(LEFT)]);
    hear(&mut shell, &[dot, press(LEFT), Event::Leaves, Event::LetGo(LEFT)]);
    hear(&mut shell, &[ON_BACKGROUND, press(LEFT), dot, Event::LetGo(LEFT)]);
    assert_eq!(shell.asks, []);
}

#[test]
fn the_dot_under_the_mouse_is_brighter() {
    let mut shell = with_desktops();
    let before = dot_colors(&shell);
    let dot = on_dot(&shell, 4);
    hear(&mut shell, &[dot]);
    let now = dot_colors(&shell);
    let changed: Vec<usize> = (0..5).filter(|dot| before[*dot] != now[*dot]).collect();
    assert_eq!(changed, [3]);
    assert!(now[3].0 > before[3].0, "more solid");
    hear(&mut shell, &[Event::Leaves]);
    assert_eq!(dot_colors(&shell), before);
}

#[test]
fn without_a_word_from_the_compositor_the_bar_is_empty() {
    assert_eq!(dot_colors(&shell()), []);
}

/// Everything that the cards say, from top to bottom.
fn said(shell: &App<Fake>) -> Vec<String> {
    let text = |shape: &Shape| if let Shape::Text(text, ..) = shape { Some(text.clone()) } else { None };
    let view = shell.screen.view(Thing::Notifications);
    view.iter().flat_map(|view| &view.parts).flat_map(|part| &part.shows).filter_map(|(_, shape)| text(shape)).collect()
}

/// The titles of the cards that aren't on their way out.
fn titles(shell: &App<Fake>) -> Vec<String> {
    let view = shell.screen.view(Thing::Notifications);
    let mut titles = Vec::new();
    for (index, part) in view.iter().flat_map(|view| view.parts.iter().enumerate()) {
        // The button that closes it comes after the card itself.
        if matches!(part.does, Some(Action::CloseNote(_)))
            && let Some((_, Shape::Text(title, ..))) = view.unwrap().parts[index - 1]
                .shows
                .iter()
                .find(|(_, shape)| matches!(shape, Shape::Text(_, Kind::Strong, _)))
        {
            titles.push(title.clone());
        }
    }
    titles
}

fn note(title: &str, lifetime: Lifetime) -> Note {
    Note {
        app: "Mail".into(),
        icon: None,
        title: title.into(),
        body: "Some words".into(),
        most_lines: 5,
        picture: None,
        lifetime,
        is_urgent: false,
        opens: None,
        choices: Vec::new(),
    }
}

const SEVEN: Lifetime = Lifetime::Time(Duration::from_secs(7));

fn send(shell: &mut App<Fake>, number: u32, note: Note) {
    shell.hear_app(Heard::Show(number, Box::new(note)));
    settle(shell);
}

/// So much time goes by, and the shell wakes up when it asked for it. Returns how often.
fn wait(shell: &mut App<Fake>, millis: u64) -> usize {
    let end = shell.now + Duration::from_millis(millis);
    let mut woke = 0;
    while let Some(next) = shell.next().filter(|next| *next <= end) {
        assert!(next >= shell.now && woke < 5000, "it never sleeps");
        TIME.with(|time| time.set(next));
        shell.round();
        woke += 1;
    }
    TIME.with(|time| time.set(end));
    settle(shell);
    woke
}

/// The mouse on the first card's own part number `part`: 0 is the card, 1 closes it, and then its buttons.
fn on_card(shell: &App<Fake>, part: usize) -> Event {
    let area = shell.screen.view(Thing::Notifications).unwrap().parts[part].area;
    Event::Moves(Thing::Notifications, (f64::from(area.x + 8), f64::from(area.y + area.height / 2)))
}

fn click(shell: &mut App<Fake>, at: Event) {
    hear(shell, &[at, press(LEFT), Event::LetGo(LEFT)]);
}

/// How long the line with its time is, if it has one.
fn time_line(shell: &App<Fake>) -> Option<i32> {
    let accent = drawn(shell.settings.theme.accent);
    let shows = &shell.screen.view(Thing::Notifications)?.parts[0].shows;
    shows
        .iter()
        .find(|(_, shape)| matches!(shape, Shape::Box { color, .. } if *color == accent))
        .map(|(area, _)| area.width)
}

fn mistakes(shell: &mut App<Fake>, text: &str) {
    shell.world.mistakes = text.into();
    settle(shell);
    wait(shell, 300);
}

#[test]
fn a_mistake_in_the_settings_stays_until_its_right_or_you_close_it() {
    let mut shell = shell();
    mistakes(&mut shell, "line 3: this\nline 9: that");
    let words = said(&shell);
    assert!(words.contains(&"line 3: this".into()) && words.contains(&"line 9: that".into()), "{words:?}");
    // It has no time, so it has no line for it, and it's still there tomorrow.
    assert_eq!(time_line(&shell), None);
    assert!(said(&shell).contains(&"Settings  ·  now".into()));
    wait(&mut shell, 24 * 60 * 60 * 1000);
    assert_eq!(titles(&shell).len(), 1);
    assert!(said(&shell).contains(&"Settings  ·  1 day ago".into()));
    // A click on it does nothing. There's a button for that.
    let card = on_card(&shell, 0);
    click(&mut shell, card);
    wait(&mut shell, 300);
    assert_eq!(titles(&shell).len(), 1);
    mistakes(&mut shell, "");
    assert!(shell.screen.view(Thing::Notifications).is_none());

    // When you've closed it, it stays away until there's something else to say.
    mistakes(&mut shell, "line 3: this");
    let close = on_card(&shell, 1);
    click(&mut shell, close);
    wait(&mut shell, 300);
    assert!(shell.screen.view(Thing::Notifications).is_none());
    mistakes(&mut shell, "line 3: this");
    assert!(shell.screen.view(Thing::Notifications).is_none());
    mistakes(&mut shell, "line 4: another");
    assert_eq!(titles(&shell).len(), 1);
    // The same one again, after it was right for a while.
    let close = on_card(&shell, 1);
    click(&mut shell, close);
    mistakes(&mut shell, "");
    mistakes(&mut shell, "line 4: another");
    assert_eq!(titles(&shell).len(), 1);
    assert_eq!(shell.tells(), [], "no app has anything to do with it");
}

/// The compositor says that you're on this desktop, and what its mode is.
fn on_desktop(shell: &mut App<Fake>, on_screen: u32, tiles_new_windows: bool) {
    shell.the_world_is(World { on_screen, tiles_new_windows, ..shell.world.clone() });
    settle(shell);
}

/// The icon on the first card.
fn sign(shell: &App<Fake>) -> Option<Icon> {
    let shows = &shell.screen.view(Thing::Notifications)?.parts[0].shows;
    shows.iter().find_map(|(_, shape)| if let Shape::Icon(icon, _) = shape { Some(*icon) } else { None })
}

#[test]
fn switching_the_mode_says_so_for_a_moment() {
    let mut shell = with_desktops();
    on_desktop(&mut shell, 2, true);
    wait(&mut shell, 300);
    assert_eq!((titles(&shell), sign(&shell)), (vec!["Tiled windows".into()], Some(Icon::TILED)));
    let words = said(&shell).join(" ");
    assert!(words.contains("Windows  ·  now") && words.contains("Desktop 2: new windows share"), "{words}");
    // A click on it does nothing.
    let card = on_card(&shell, 0);
    click(&mut shell, card);
    hear(&mut shell, &[Event::Leaves]);
    wait(&mut shell, 1700);
    let left = time_line(&shell).unwrap();
    assert!((100..150).contains(&left), "{left}");

    // Again before it's gone: it's the same card, with all of its time.
    on_desktop(&mut shell, 2, false);
    assert_eq!((titles(&shell), sign(&shell)), (vec!["Floating windows".into()], Some(Icon::FLOATING)));
    assert!(time_line(&shell).unwrap() > 340);
    wait(&mut shell, 2900);
    assert_eq!(titles(&shell).len(), 1);
    wait(&mut shell, 400);
    assert!(shell.screen.view(Thing::Notifications).is_none());
    assert_eq!((shell.next(), shell.tells()), (None, Vec::new()));
}

#[test]
fn a_closed_card_about_the_mode_comes_back_when_you_switch_again() {
    let mut shell = with_desktops();
    for tiled in [true, false, true, false, true] {
        on_desktop(&mut shell, 2, tiled);
        wait(&mut shell, 300);
        assert_eq!(titles(&shell).len(), 1);
        let close = on_card(&shell, 1);
        click(&mut shell, close);
        wait(&mut shell, 300);
        assert!(shell.screen.view(Thing::Notifications).is_none());
    }
    // Also when it's still on its way out.
    on_desktop(&mut shell, 2, false);
    let close = on_card(&shell, 1);
    click(&mut shell, close);
    on_desktop(&mut shell, 2, true);
    wait(&mut shell, 300);
    assert_eq!(titles(&shell), ["Tiled windows"]);
}

#[test]
fn only_switching_the_mode_says_something_about_it() {
    // When the shell starts it hears the mode too, but you did nothing.
    let mut shell = shell();
    shell.the_world_is(World { desktops: 5, on_screen: 1, tiles_new_windows: true, ..World::default() });
    settle(&mut shell);
    // And another desktop has its own.
    for (desktop, tiled) in [(2, false), (3, true), (1, true), (2, false)] {
        on_desktop(&mut shell, desktop, tiled);
    }
    let fewer = World { desktops: 3, ..shell.world.clone() };
    shell.the_world_is(fewer);
    settle(&mut shell);
    assert_eq!(titles(&shell), [""; 0]);
    // It's next to what else there is, and closes nothing.
    send(&mut shell, 1, note("Mail", Lifetime::Stays));
    on_desktop(&mut shell, 2, true);
    assert_eq!(titles(&shell), ["Tiled windows", "Mail"]);
}

#[test]
fn a_card_goes_when_its_time_is_up_and_the_line_shows_how_much_is_left() {
    let mut shell = shell();
    send(&mut shell, 1, note("one", SEVEN));
    // First it has to be there.
    wait(&mut shell, 700);
    let all = time_line(&shell).unwrap() * 10 / 9;
    wait(&mut shell, 2800);
    assert!((time_line(&shell).unwrap() - all / 2).abs() <= 2);
    wait(&mut shell, 3400);
    assert_eq!((titles(&shell), shell.tells()), (vec!["one".into()], vec![]));
    wait(&mut shell, 200);
    // It folds away, and only then its app hears that it's gone.
    assert_eq!((titles(&shell), shell.tells()), (vec![], vec![]));
    assert!(shell.screen.view(Thing::Notifications).is_some());
    wait(&mut shell, 300);
    assert!(shell.screen.view(Thing::Notifications).is_none());
    assert_eq!(shell.tells(), [Tell::Ended(1, End::Expired)]);
    assert_eq!(shell.next(), None, "now it rests");
}

#[test]
fn its_time_stands_still_while_the_mouse_is_on_it() {
    let mut shell = shell();
    send(&mut shell, 1, note("one", SEVEN));
    wait(&mut shell, 3500);
    let (before, card) = (time_line(&shell), on_card(&shell, 0));
    hear(&mut shell, &[card]);
    assert!(wait(&mut shell, 50_000) < 5, "nothing moves, so there's nothing to do");
    assert_eq!((time_line(&shell), titles(&shell)), (before, vec!["one".into()]));
    hear(&mut shell, &[Event::Leaves]);
    wait(&mut shell, 3000);
    assert_eq!(titles(&shell), ["one"]);
    wait(&mut shell, 1000);
    assert_eq!(titles(&shell), [""; 0]);
}

#[test]
fn the_newest_card_is_on_top_and_a_changed_one_stays_where_it_is() {
    let mut shell = shell();
    for (number, title) in [(1, "one"), (2, "two"), (3, "three")] {
        send(&mut shell, number, note(title, SEVEN));
    }
    assert_eq!(titles(&shell), ["three", "two", "one"]);
    wait(&mut shell, 5000);
    send(&mut shell, 2, note("new", SEVEN));
    assert_eq!(titles(&shell), ["three", "new", "one"]);
    // Its time starts again.
    wait(&mut shell, 5000);
    assert_eq!(titles(&shell), ["new"]);
    // Its app takes it back, and changes its mind before it's gone.
    shell.hear_app(Heard::Close(2));
    wait(&mut shell, 100);
    assert_eq!(titles(&shell), [""; 0]);
    send(&mut shell, 2, note("again", Lifetime::Stays));
    assert_eq!(titles(&shell), ["again"]);
    shell.hear_app(Heard::Close(2));
    wait(&mut shell, 300);
    let ends = [1, 3].map(|number| Tell::Ended(number, End::Expired));
    let mut told = shell.tells();
    assert_eq!(told.pop(), Some(Tell::Ended(2, End::ByApp)));
    assert!(told.len() == 2 && ends.iter().all(|end| told.contains(end)), "{told:?}");
}

#[test]
fn a_click_does_what_the_app_said_it_would() {
    let choice = |name: &str, text: &str| Choice { name: name.into(), text: text.into() };
    let choices = vec![choice("yes", "Answer"), choice("no", "Not now")];
    let asks = Note { choices, opens: Some("default".into()), ..note("call", Lifetime::Stays) };
    for (part, name) in [(0, "default"), (2, "yes"), (3, "no")] {
        let mut shell = shell();
        send(&mut shell, 5, asks.clone());
        wait(&mut shell, 300);
        let at = on_card(&shell, part);
        click(&mut shell, at);
        wait(&mut shell, 300);
        assert_eq!(shell.tells(), [Tell::Chosen(5, name.into()), Tell::Ended(5, End::ByYou)]);
    }
    // A second click, while it's on its way out, does nothing.
    let mut shell = shell();
    send(&mut shell, 5, asks);
    let at = on_card(&shell, 1);
    click(&mut shell, at);
    click(&mut shell, at);
    wait(&mut shell, 300);
    assert_eq!(shell.tells(), [Tell::Ended(5, End::ByYou)]);
}

#[test]
fn more_cards_than_fit_wait_until_theres_room() {
    let mut shell = shell();
    for number in 1..=60 {
        send(&mut shell, number, note(&number.to_string(), SEVEN));
    }
    wait(&mut shell, 300);
    let size = shell.screen.view(Thing::Notifications).unwrap().size;
    assert!(size.1 <= SCREEN.1 - shell.settings.bar.size - shell.settings.dock.size, "{size:?}");
    let seen = titles(&shell);
    assert!(seen.len() > 2 && seen[0] == "60", "{seen:?}");
    // The oldest ones made way, and everyone else gets a turn: you have the time to read each.
    let mut all = seen;
    for _ in 0..40 {
        wait(&mut shell, 3000);
        all.extend(titles(&shell));
    }
    assert!((11..=60).all(|number| all.contains(&number.to_string())));
    assert!(shell.screen.view(Thing::Notifications).is_none());
    assert_eq!(shell.tells().len(), 60);
}

/// How solid what's behind the button is, from 0 to 255.
fn behind(shell: &App<Fake>, part: usize) -> u32 {
    match shell.screen.view(Thing::Notifications).unwrap().parts[part].shows[0].1 {
        Shape::Box { color, .. } => color.0 >> 24,
        _ => panic!("a button starts with what's behind it"),
    }
}

#[test]
fn a_button_lights_up_under_the_mouse_and_fades_when_it_leaves() {
    let mut shell = shell();
    let choices = vec![Choice { name: "a".into(), text: "Answer".into() }];
    send(&mut shell, 1, Note { choices, ..note("one", Lifetime::Stays) });
    wait(&mut shell, 300);
    assert_eq!([1, 2].map(|part| behind(&shell, part)), [0, 0x0D]);
    let close = on_card(&shell, 1);
    hear(&mut shell, &[close]);
    assert!(wait(&mut shell, 80) >= 4, "it goes in steps");
    assert!((1..0x0F).contains(&behind(&shell, 1)));
    wait(&mut shell, 100);
    assert_eq!([1, 2].map(|part| behind(&shell, part)), [0x0F, 0x0D]);
    let button = on_card(&shell, 2);
    hear(&mut shell, &[button]);
    wait(&mut shell, 200);
    assert_eq!([1, 2].map(|part| behind(&shell, part)), [0, 0x0F]);
    assert!(wait(&mut shell, 50_000) < 3, "then it rests");
}

#[test]
fn the_mouse_is_a_hand_only_on_what_you_can_click() {
    let mut shell = with_desktops();
    send(&mut shell, 1, note("one", Lifetime::Stays));
    let is_hand = |shell: &mut App<Fake>, at: Event| {
        hear(shell, &[at]);
        shell.is_on_something()
    };
    let (card, close, dot) = (on_card(&shell, 0), on_card(&shell, 1), on_dot(&shell, 2));
    // This card has nothing to open.
    assert_eq!(
        [ON_BACKGROUND, card, close, dot, Event::Leaves].map(|at| is_hand(&mut shell, at)),
        [false, false, true, true, false]
    );
    send(&mut shell, 1, Note { opens: Some("default".into()), ..note("one", Lifetime::Stays) });
    assert!(is_hand(&mut shell, card));
}

#[test]
fn without_animations_cards_come_and_go_at_once_and_their_time_goes_by_in_seconds() {
    let mut shell = shell();
    shell.settings.general.animations = false;
    settle(&mut shell);
    send(&mut shell, 1, note("one", SEVEN));
    // It's solid in the first picture, and all of its time is still there.
    let solid = |shell: &App<Fake>| behind(shell, 0);
    let all = time_line(&shell).unwrap();
    assert_eq!(solid(&shell), 0xFF);
    let close = on_card(&shell, 1);
    wait(&mut shell, 990);
    assert_eq!(time_line(&shell), Some(all));
    let drawn = shell.screen.drawn;
    assert!(wait(&mut shell, 5000) <= 6 && shell.screen.drawn == drawn + 5, "one picture a second");
    assert!((time_line(&shell).unwrap() - all * 2 / 7).abs() <= 1);
    // It still gets all of its time, and then it's gone in one step.
    wait(&mut shell, 1000);
    assert_eq!(titles(&shell), ["one"]);
    wait(&mut shell, 10);
    assert!(shell.screen.view(Thing::Notifications).is_none());
    assert_eq!(shell.tells(), [Tell::Ended(1, End::Expired)]);

    // Its button lights up at once, and closes it at once.
    send(&mut shell, 2, note("two", Lifetime::Stays));
    hear(&mut shell, &[close]);
    assert_eq!(behind(&shell, 1), 0x0F);
    click(&mut shell, close);
    assert!(shell.screen.view(Thing::Notifications).is_none());
    assert_eq!(shell.next(), None);
}

/// Only what's different is drawn again. After that it has to look like it does when all of it is new.
#[test]
fn drawing_only_whats_different_looks_the_same() {
    let mut shell = shell();
    // What's on two sheets that are used in turn, and what you saw last.
    let (mut sheets, mut seen) = ([(None::<View>, Vec::new()), (None, Vec::new())], None::<(View, Vec<_>)>);
    let choices = vec![Choice { name: "a".into(), text: "Answer".into() }];
    let (mut small, mut steps) = (0, 0);
    for step in 0..14 {
        match step {
            0 => send(&mut shell, 1, note("one", SEVEN)),
            4 => send(&mut shell, 2, Note { choices: choices.clone(), ..note("two", Lifetime::Stays) }),
            7 => {
                let button = on_card(&shell, 2);
                hear(&mut shell, &[button]);
            }
            9 => shell.hear_app(Heard::Close(1)),
            _ => {}
        }
        wait(&mut shell, if (3..9).contains(&step) { 500 } else { 60 });
        let view = shell.screen.view(Thing::Notifications).unwrap().clone();
        let mut fresh = vec![[0; 4]; (view.size.0 * view.size.1) as usize];
        view.paint(None, &mut shell.text, &mut fresh);
        let (before, pixels) = &mut sheets[step % 2];
        let before = before.replace(view.clone()).filter(|before| before.size == view.size);
        pixels.resize(fresh.len(), [0; 4]);
        view.paint(before.as_ref(), &mut shell.text, pixels);
        assert!(*pixels == fresh, "step {step}");
        // The compositor only reads again what we say is different.
        let new = view.different(seen.as_ref().map(|(view, _)| view));
        if let Some((_, old)) = seen.filter(|(old, _)| old.size == view.size) {
            let at = |index: usize| ((index % view.size.0 as usize) as f64, (index / view.size.0 as usize) as f64);
            let is_new = |index| new.iter().any(|area| area.contains(at(index).0, at(index).1));
            assert!((0..fresh.len()).all(|index| old[index] == fresh[index] || is_new(index)), "step {step}: {new:?}");
        }
        steps += 1;
        small += usize::from(new.iter().map(|area| area.width * area.height).sum::<i32>() < 10_000);
        seen = Some((view, fresh));
    }
    assert!(small >= steps / 3, "only {small} of {steps} times it was less than everything");
}

#[test]
fn cards_are_on_the_side_of_the_bar_and_fit_their_text() {
    let mut shell = shell();
    send(&mut shell, 1, note("one", Lifetime::Stays));
    let is_at_bottom = |shell: &App<Fake>| {
        let place = shell.screen.open.iter().find(|(thing, ..)| *thing == Thing::Notifications).unwrap().1;
        matches!(place, Place::Corner { at_bottom: true, .. })
    };
    assert!(!is_at_bottom(&shell));
    shell.settings.bar.edge = Edge::Bottom;
    settle(&mut shell);
    assert!(is_at_bottom(&shell));
    let height = |shell: &App<Fake>| shell.screen.view(Thing::Notifications).unwrap().size.1;
    wait(&mut shell, 300);
    let before = height(&shell);
    shell.settings.theme.text_size += 4;
    settle(&mut shell);
    assert!(height(&shell) > before);
}

#[test]
fn cards_have_the_corners_of_the_menu_and_the_colours_of_the_theme() {
    let mut shell = shell();
    shell.settings.menu.corner_radius = 5;
    shell.settings.theme.text_dim = oblio_settings::Color(0x112233);
    send(&mut shell, 1, note("one", Lifetime::Stays));
    wait(&mut shell, 1000);
    let shows = &shell.screen.view(Thing::Notifications).unwrap().parts[0].shows;
    assert!(matches!(shows[0].1, Shape::Box { radius: 5, .. }), "{:?}", shows[0]);
    let colors = |of: Kind| {
        shows.iter().filter_map(move |(_, shape)| match shape {
            Shape::Text(_, kind, color) if *kind == of => Some(*color),
            _ => None,
        })
    };
    assert_eq!(colors(Kind::Tiny).collect::<Vec<_>>(), [Color(0xFF112233)], "who it's from");
    assert_eq!(colors(Kind::Strong).collect::<Vec<_>>(), [drawn(shell.settings.theme.text)], "the title");
}

#[test]
fn a_screen_that_shows_nothing_doesnt_stop_us() {
    let mut shell = shell();
    shell.screen.broken = true;
    shell.settings.theme.background = oblio_settings::Color(0);
    settle(&mut shell);
    shell.screen.broken = false;
    settle(&mut shell);
    assert_eq!(shell.screen.view(Thing::Background).unwrap().back, Shape::Fill(Color(0xFF000000)));
}

/// Whatever you do and however the settings change, what you see is what it should be, and it comes to rest.
#[test]
fn whatever_happens() {
    let mut number: u64 = 0x9E3779B97F4A7C15;
    let mut roll = move |most: u64| {
        number ^= number << 13;
        number ^= number >> 7;
        number ^= number << 17;
        number % most
    };
    let mut shell = with_desktops();
    for step in 0..3000 {
        let there: Vec<(Thing, (i32, i32))> =
            shell.screen.open.iter().filter_map(|(thing, _, _, view)| Some((*thing, view.as_ref()?.size))).collect();
        let (thing, size) = there[roll(there.len() as u64) as usize];
        let at = (roll(size.0 as u64) as f64, roll(size.1 as u64) as f64);
        match roll(24) {
            0..=3 => shell.hear(Event::Moves(thing, at)),
            4 => shell.hear(Event::Leaves),
            5 | 6 => shell.hear(Event::Press { button: [Button::Right, LEFT][roll(2) as usize], number: step }),
            7 | 8 => shell.hear(Event::LetGo([Button::Right, LEFT][roll(2) as usize])),
            9 => shell.hear(Event::Key([Key::Up, Key::Down, Key::Enter, Key::Escape][roll(4) as usize])),
            10 => shell.hear(Event::MenuGone),
            11 => shell.settings.bar.show = roll(2) == 0,
            12 => shell.settings.bar.edge = [Edge::Top, Edge::Left, Edge::Right, Edge::Bottom][roll(4) as usize],
            // The compositor decides, and sometimes you did it with a key.
            13 => (shell.world.desktops, shell.world.on_screen) = (1 + roll(10) as u32, 1),
            16 => shell.world.mistakes = ["", "line 1: a", "line 1: a\nline 2: b"][roll(3) as usize].into(),
            14 => match shell.asks.pop() {
                Some(Ask::GoTo(desktop)) => shell.world.on_screen = desktop,
                Some(Ask::OpenTerminalOnDesktop) | None => {
                    shell.world.on_screen = 1 + roll(shell.world.desktops.into()) as u32
                }
            },
            18 | 19 => {
                let lifetime = if roll(3) == 0 { Lifetime::Stays } else { SEVEN };
                let choices = vec![Choice { name: "a".into(), text: "b".into() }];
                shell.hear_app(Heard::Show(1 + roll(9) as u32, Box::new(Note { choices, ..note("title", lifetime) })));
            }
            20 => shell.hear_app(Heard::Close(1 + roll(9) as u32)),
            21 => TIME.with(|time| time.set(time.get() + Duration::from_millis(roll(4000)))),
            15 => shell.settings.dock.edge = [Edge::Top, Edge::Left, Edge::Right, Edge::Bottom][roll(4) as usize],
            17 => shell.settings.general.animations = roll(2) == 0,
            22 => {
                let tiles_new_windows = !shell.world.tiles_new_windows;
                shell.the_world_is(World { tiles_new_windows, ..shell.world.clone() });
            }
            _ => shell.settings.theme.text_size = 10 + roll(3) as i32,
        }
        // Sometimes more happens before the compositor answers.
        if roll(3) == 0 {
            continue;
        }
        settle(&mut shell);
        let drawn = shell.screen.drawn;
        settle(&mut shell);
        assert_eq!(shell.screen.drawn, drawn, "it goes on drawing, step {step}");
        assert!(shell.next().is_none_or(|next| next > shell.now), "it never sleeps, step {step}");
        assert_eq!(shell.screen.view(Thing::Menu).is_some(), shell.menu.place().is_some());
        assert_eq!(shell.screen.view(Thing::Bar).is_some(), shell.settings.bar.show);
        if shell.settings.bar.show {
            assert_eq!(dot_colors(&shell).len(), shell.world.desktops as usize);
        }
        assert!(shell.asks.iter().all(|ask| !matches!(ask, Ask::GoTo(desktop) if !(1..=10).contains(desktop))));
        if shell.menu.place().is_some() {
            assert_eq!(lit(&shell), Vec::from_iter(shell.hand.on(Thing::Menu)));
            // You can only be on something that you can choose.
            let view = shell.screen.view(Thing::Menu).unwrap();
            assert!(lit(&shell).iter().all(|row| view.parts[*row].does.is_some()));
        }
    }
}
