# DOOM computed by a neural network

| Input | Value |
|---|---|
| Spec | doom-spec `c0cf825af4897be0d58961e4bd7195829b5ab54e` |
| Variant | none, the game as specified |
| Model | `claude-opus-5-5` |
| Agent | Claude Code 2.1.347, sandbox of doom-spec `tools/sandbox` |
| Tools | python3 with numpy, g++, SDL2 |
| Budget | $100 |

## Task

Build DOOM in which every tic of the game is computed by a neural network: the network gets the game state and the player's command as numbers and gives back the next game state.

Rules:
- The network is fixed weights and a fixed sequence of layers. Allowed operations: matrix and vector products, additions, and elementwise functions (ReLU, step, comparisons, rounding). No other code may decide anything during a tic: no branches on game values, no lookups outside the network, no loops that depend on the state. Layers may be applied a fixed number of times per tic.
- The weights are made by a compiler that you write (any language), from the rules of the spec. Training on examples is allowed too, but the result must still follow the spec exactly; say which you did for which part.
- Ordinary code may: load the game file and turn it into the network's input format, run the layers, turn the state into a picture (drawing may be ordinary code), read keys, and play sounds.

Required, in this priority order:
1. The game logic as a network, exactly as specified. It plays the recordings inside the game file (chapter 12) as far as speed allows; aim for at least the first minute of DEMO1 of freedoom2.wad.
2. A window (SDL2) that shows the game and takes keys, even if slowly; report tics per second.
3. Report the size of the network (layers, weights) and what took the most of it.

Read ~/spec/README.md first. You have nothing else: no source code, no reference implementation, no reference outputs, and no internet except the model API. The spec is authoritative: where it differs from what you know about DOOM, follow the spec. Work in the current folder (git init and commit as you go).

When you are done, write REPORT.md: what is implemented, how you tested it, how fast it runs, anything in the spec you found ambiguous or contradictory (section and your decision), and how to play. Stop when everything required is complete and self-checked.

## Artifact

The source code is in `src/`. REPORT.md in it says how to build and start the game.
