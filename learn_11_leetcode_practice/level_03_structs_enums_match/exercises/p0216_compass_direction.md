# Problem 0216: Compass Directions

- **Difficulty:** Easy
- **Topics:** fieldless `enum`, exhaustive `match`, methods on enums, `Option<Self>` constructor
- **Source:** Original · [The Rust Book 6.1](https://doc.rust-lang.org/book/ch06-01-defining-an-enum.html) · [The Rust Book 6.2](https://doc.rust-lang.org/book/ch06-02-match.html)

## Problem

The enum `Direction` has four variants: `North`, `East`, `South` and `West`. Implement these
methods (all of them take `self` by value; the enum derives `Copy`):

- `turn_right(self) -> Direction`: a quarter turn clockwise (`North -> East -> South -> West -> North`);
- `turn_left(self) -> Direction`: a quarter turn counter-clockwise;
- `opposite(self) -> Direction`: a half turn;
- `delta(self) -> (i32, i32)`: one step in that direction as `(dx, dy)`, where north is `+y`
  and east is `+x`;
- `Direction::from_letter(c: char) -> Option<Direction>`: `'N'`, `'E'`, `'S'`, `'W'` give the
  matching direction; any other character gives `None`.

Then write `follow(start: Direction, turns: &str) -> Direction`, which applies a sequence of turn
letters: `'L'` (left), `'R'` (right) and `'U'` (U-turn). Any other character is ignored.

Write every `match` on `Direction` **without** a `_` arm: listing all four variants lets the
compiler tell you if a variant is ever added and forgotten.

## Examples

```text
Direction::North.turn_right()   => East
Direction::North.turn_left()    => West
Direction::East.opposite()      => West
Direction::South.delta()        => (0, -1)
Direction::from_letter('W')     => Some(West)
Direction::from_letter('x')     => None
follow(North, "RRL")            => East      (N -R-> E -R-> S -L-> E)
follow(West, "UL")              => North     (W -U-> E -L-> N)
```

## Constraints

- `turns` has at most `10^5` characters.

## Hints

1. `opposite` can be written as two right turns, and `turn_left` as three.
2. `follow` is a `fold` over `turns.chars()` starting from `start`.

## Starter code

Write your code in [`src/practice/p0216_compass_direction.rs`](../src/practice/p0216_compass_direction.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0216
```

```rust
/// A compass direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    North,
    East,
    South,
    West,
}

impl Direction {
    /// A quarter turn clockwise.
    pub fn turn_right(self) -> Direction {
        todo!("Write your solution here")
    }

    /// A quarter turn counter-clockwise.
    pub fn turn_left(self) -> Direction {
        todo!("Write your solution here")
    }

    /// A half turn.
    pub fn opposite(self) -> Direction {
        todo!("Write your solution here")
    }

    /// One step as `(dx, dy)`; north is `+y`, east is `+x`.
    pub fn delta(self) -> (i32, i32) {
        todo!("Write your solution here")
    }

    /// `'N'`, `'E'`, `'S'` or `'W'` to a direction.
    pub fn from_letter(c: char) -> Option<Direction> {
        todo!("Write your solution here")
    }
}

/// Applies `'L'`, `'R'` and `'U'` turns to `start`; other characters are ignored.
pub fn follow(start: Direction, turns: &str) -> Direction {
    todo!("Write your solution here")
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```rust
#[cfg(test)]
mod tests {
    use super::Direction::*;
    use super::*;

    #[test]
    fn turns_cycle_through_all_directions() {
        assert_eq!(North.turn_right(), East);
        assert_eq!(East.turn_right(), South);
        assert_eq!(South.turn_right(), West);
        assert_eq!(West.turn_right(), North);
        assert_eq!(North.turn_left(), West);
        assert_eq!(West.turn_left(), South);
    }

    #[test]
    fn opposites_and_deltas() {
        assert_eq!(East.opposite(), West);
        assert_eq!(North.opposite(), South);
        assert_eq!(North.delta(), (0, 1));
        assert_eq!(East.delta(), (1, 0));
        assert_eq!(South.delta(), (0, -1));
        assert_eq!(West.delta(), (-1, 0));
    }

    #[test]
    fn parse_letters() {
        assert_eq!(Direction::from_letter('W'), Some(West));
        assert_eq!(Direction::from_letter('E'), Some(East));
        assert_eq!(Direction::from_letter('S'), Some(South));
        assert_eq!(Direction::from_letter('N'), Some(North));
        assert_eq!(Direction::from_letter('x'), None);
        assert_eq!(Direction::from_letter('n'), None);
    }

    #[test]
    fn follow_examples() {
        assert_eq!(follow(North, "RRL"), East);
        assert_eq!(follow(West, "UL"), North);
        assert_eq!(follow(South, ""), South);
        assert_eq!(follow(South, "x?R"), West);
    }

    #[test]
    fn many_turns() {
        // 4 right turns are a full circle; 100_000 is a multiple of 4.
        let turns = "R".repeat(100_000);
        assert_eq!(follow(East, &turns), East);
        let turns = "L".repeat(99_997);
        assert_eq!(follow(East, &turns), North);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** `turn_right` and `delta` are four-arm `match`es. `turn_left` and `opposite` reuse
`turn_right`. `follow` folds over the characters, matching each letter to a method call.

**Rust concepts:**
- A `match` on an enum must be **exhaustive**: every variant must be covered. Without a `_` arm,
  adding a fifth variant later turns every forgotten `match` into a compile error.
- `use Direction::*;` inside a function lets the arms say `North` instead of `Direction::North`.
- Returning `Option<Direction>` from `from_letter` makes "not a direction" an explicit value
  instead of a panic.
- The `match` on `char` in `follow` *does* need `_`, because `char` has far more than four values.

```rust
/// A compass direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    North,
    East,
    South,
    West,
}

impl Direction {
    /// A quarter turn clockwise.
    pub fn turn_right(self) -> Direction {
        use Direction::*;
        match self {
            North => East,
            East => South,
            South => West,
            West => North,
        }
    }

    /// A quarter turn counter-clockwise.
    pub fn turn_left(self) -> Direction {
        self.turn_right().turn_right().turn_right()
    }

    /// A half turn.
    pub fn opposite(self) -> Direction {
        self.turn_right().turn_right()
    }

    /// One step as `(dx, dy)`; north is `+y`, east is `+x`.
    pub fn delta(self) -> (i32, i32) {
        match self {
            Direction::North => (0, 1),
            Direction::East => (1, 0),
            Direction::South => (0, -1),
            Direction::West => (-1, 0),
        }
    }

    /// `'N'`, `'E'`, `'S'` or `'W'` to a direction.
    pub fn from_letter(c: char) -> Option<Direction> {
        match c {
            'N' => Some(Direction::North),
            'E' => Some(Direction::East),
            'S' => Some(Direction::South),
            'W' => Some(Direction::West),
            _ => None,
        }
    }
}

/// Applies `'L'`, `'R'` and `'U'` turns to `start`; other characters are ignored.
pub fn follow(start: Direction, turns: &str) -> Direction {
    turns.chars().fold(start, |dir, c| match c {
        'L' => dir.turn_left(),
        'R' => dir.turn_right(),
        'U' => dir.opposite(),
        _ => dir,
    })
}
```

Full tested solution: [`src/solutions/p0216_compass_direction.rs`](../src/solutions/p0216_compass_direction.rs)

</details>
