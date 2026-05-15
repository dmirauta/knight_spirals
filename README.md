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

![Image](./resources/saw.png)
Not quite rock-paper-scissors.

![Image](./resources/hilbert.png)
Following a Hilbert curve rather than a spiral.

## NOTES

It seems harder to get interesting patterns from following a Hilbert curve rather than a spiral.
On a spiral, the Euclidean-near contestations that each piece makes, are also near along the curve, at least early on.
On a Hilbert curve on the other hand, we might not have as much competition on early moves.
This might make it difficult to seed dominance in some region (by pushing a rival out), that would otherwise grow.
The fill process in any given quadrant is also fairly similar to any other quadrant, so on larger scales the emergent pattern is very homogenous, though on very small scales there can be some interesting variation.

## TODOS

- More than one kind of piece per faction (e.g. red and blue take turns, but every other of its turns red plays a knight, the other time another kind of piece).
- Follow more user programmable behaviour through lua or rhai (or whatever embeddable scripting language)?
