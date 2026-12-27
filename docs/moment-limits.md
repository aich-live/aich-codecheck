# Least and largest moments

[`tests/moment_limits.rs`](../tests/moment_limits.rs) compares both limits of a beam with bars on one face with
an independent equilibrium: plane sections, parabola-rectangle concrete without tension and without the part that
the bars displace, integrated by chords parallel to the neutral axis. The utilisations agree within 0.02 %.

| N kN | My kN m | Mz kN m | Multiples in equilibrium | Utilisation | Before |
|---:|---:|---:|---|---:|---:|
| −10.880 | −0.121 | −0.968 | up to 15.8 | 0.063 | 0.063 |
| −12.637 | −0.046 | −1.125 | 0.03 to 6.7 | 0.148 | infinite |
| −13.981 | −0.655 | −1.317 | 0.25 to 12.2 | 0.250 | 0.082 |
| −15.402 | −0.020 | −0.700 | none | infinite | infinite |
| −13.981 | −0.131 | −0.263 | 1.25 to 61.1 | 1.250 | 0.016 |

The unit tests in `src/block/tests/line.rs` compare the search with scans of up to 20,000 directions, for 180
lines that mostly touch the edge of the curve. They also measure what the change between the two laws costs.
Nothing steps where the axial force passes what the section holds without a moment, because the least moment
starts there at zero. A step remains where the line of the moments leaves the curve of the block and still meets
that of the parabola-rectangle law. At 200 such places the utilisation falls by 0.2 to 7.2 %, with a median of
1.2 %. Before, it rose to infinity there.

The least moment is the smallest of all crossings, so one crossing below the limit of the block shows that it
cannot govern. The search looks for such a crossing first and goes on only without one. Median time of a
station, in one process on three virtual cores without other load:

| Beams with unequal bars | Before µs | Now µs |
|---|---:|---:|
| Compression, one axis | 423 | 481 |
| Compression, both axes | 179 | 278 |
| Tension, both axes | 179 | 272 |

Columns, walls and beams without axial force take the same time within 5 %.

Of 268,300 stations that `identical.py` compared with version 0.6.3, both versions refuse 4,620 and 618
changed. All are beams with unequal bars under a tension or a compression that they cannot hold without a
moment. In 615 of them the least moment governs now, and three were infinite before.
