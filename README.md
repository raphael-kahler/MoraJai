# Mora Jai

A solver for the Mora Jai puzzles from the game [Blue Prince](https://www.blueprincegame.com), written in Rust.

- Presets for all puzzles appearing in the game
- Edit and create custom puzzles
- Compute and show solutions for puzzles

![Screenshot of the app showing the GUI](/docs/solver-app.png)

## Game Mechanics

The goal is make the corner buttons of the inner grid match the color of the outside four corner buttons. Pressing any button on the inner grid causes changes based on the color of the button.

| Color | Effect |
| ----- | ------ |
| Gray | No effect |
| Black | Move all colors in the row to the right, looping around |
| Green | Swap color with the button on the opposite end of the grid |
| Pink | Rotate neighbors clockwise, looping around |
| Yellow | Move color down, swapping with below color |
| Violet | Move color up, swapping with above color |
| White | Switch neighboring gray buttons to own color, then switch self to gray |
| Red | Turn black buttons red, then turn white buttons black |
| Orange | Change color to be the same as majority of neighbors |
| Blue | Copies ability of the color in the center of the grid |

## Technical Details

The code is split into two packages:

- The `mora-jai` package which contains the game logic and the solver algorithm.
- The `mora-jai-app` package which is the GUI application built on top of the game logic package. It is implemented using the [iced](https://iced.rs) GUI library.

To run:

```sh
cd mora-jai-app
cargo run
```

## References

Mora Jai box presets referenced from [kkawabat's MoraJaiBox](https://github.com/kkawabat/MoraJaiBox/blob/main/scripts/mora_jai_boxes.js).