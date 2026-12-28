# oblio-shell

What you see on Oblio besides windows. For now that's a background with a menu when you right-click it, and an empty bar and dock. A work in progress, in an unstable state.

    ./try

This builds the shell and the compositor, which has to be in the folder next to this one, and opens Oblio in a window.

    ./try again

This builds what you changed and swaps it in while Oblio runs. Terminals and other apps made with Qt 6 stay open; other apps close.

On a computer that runs Oblio you don't need `./try`: `oblio-desktop try` swaps your version into the desktop you're using. See
[Working on the desktop](https://github.com/oblio-os/oblio-workbench/blob/main/doc/work/DESKTOP.md), and
[Desktop](https://github.com/oblio-os/oblio-workbench/blob/main/doc/parts/DESKTOP.md) for how it's built.

The font, the colours and the text size are the ones in Oblio's settings file. The icons are from WhiteSur: see [icons](icons/README.md).

## License

GPL-3.0-or-later.
