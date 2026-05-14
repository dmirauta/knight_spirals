# Knight spirals

"Infinite" chessboard patterns (a set size in this app).
Related to Numberphile videos [red & black knights](https://www.youtube.com/watch?v=UiX4CFIiegM) and [amazing chessboard patterns](https://www.youtube.com/watch?v=VgmDuBCayPw).
Access the online interactive [demo](https://dmirauta.github.io/knight_spirals/).

## Examples

![Image](./resources/mutual.png)
Normal 3-way mutual contestation.

![Image](./resources/rps_knights.png)
Rock-paper-scissors style (rock is threatened by scissors but not by paper, etc).

![Image](./resources/rps_varied.png)
Rock-paper-scissors and some pieces have non-knight movement patterns.

## TODO

- Use a single image, with one pixel per cell, rather than individual squares per cell for performance, to be able to simulate larger regions.
- User variable simregion radius.
- Follow Hilbert and other space-filling curves? (rather than just spirals)
- More than one kind of piece per faction (e.g. red and blue take turns, but every other of its turns red plays a knight, the other time another kind of piece).
- Follow more user programmable behaviour through lua or rhai (or whatever embeddable scripting language)?
