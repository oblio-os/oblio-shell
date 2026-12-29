# oblio-shell

What you see on Oblio besides windows. For now that's a background with a menu when you right-click it, a bar with your desktops, an empty dock, and notifications. A work in progress, in an unstable state.

    ./try

This builds the shell and the compositor, and opens Oblio in a window. The shell is built with a part of the compositor's code, so
[oblio-compositor](https://github.com/oblio-os/oblio-compositor) has to be in the folder next to this one.

    ./try again

This builds what you changed and swaps it in while Oblio runs. Terminals and other apps made with Qt 6 stay open; other apps close.

On a computer that runs Oblio you don't need `./try`: `oblio-desktop try` swaps your version into the desktop you're using, and
`oblio-desktop official` goes back.

The font, the colours and the text size are the ones in Oblio's settings file. The icons are from WhiteSur: see [assets/icons](assets/icons/README.md).

To add something to the screen, start with [src/thing.rs](src/thing.rs): put it in the list, and the compiler says what's left to do. Which
part does what is at the top of [src/main.rs](src/main.rs).

## License

GPL-3.0-or-later.
