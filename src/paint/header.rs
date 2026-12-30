use crate::grid::{Grid, SIDE, letters};
use crate::palette::Ink;

/// Writes a title on the frame, and perhaps a count after its sign. `title` is what it says in a
/// number of cells.
pub fn header(grid: &mut Grid, title: impl Fn(usize) -> String, sign: char, count: Option<u32>) {
    let last = SIDE - 1;
    let inside = SIDE as usize - 2;
    let Some(count) = count else {
        grid.say(1, 0, &title(inside), Ink::CREAM, Ink::BLACK);
        return;
    };
    let digits = match count {
        0..1_000 => count.to_string(),
        _ => format!("{}k", count / 1_000),
    };
    // The sign takes a cell too.
    let title = title(inside - 1 - digits.len());
    let room = inside - 1 - letters(&title).count();
    let width = if count < 1_000 { room.min(3) } else { 0 };
    let zeros = "0".repeat(width.saturating_sub(digits.len()));
    let x = last - (zeros.len() + digits.len()) as i32;
    grid.say(1, 0, &title, Ink::CREAM, Ink::BLACK);
    grid.put(x - 1, 0, sign, Ink::CREAM, Ink::BLACK);
    grid.say(x, 0, &zeros, Ink::ASH, Ink::BLACK);
    grid.say(
        last - digits.len() as i32,
        0,
        &digits,
        Ink::GOLD,
        Ink::BLACK,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::font::shape;
    use crate::paint::border;
    use crate::slots::cut;

    /// The first row of a header, as runs of one ink: the frame's own line shows as dashes.
    fn top(title: &str, count: Option<u32>) -> Vec<(String, Ink)> {
        let mut grid = Grid::new();
        border(&mut grid, (0, 0), (SIDE, SIDE), Ink::KHAKI);
        header(&mut grid, |width| cut(title, width), '★', count);
        let known = format!("─★…{title}0123456789k");
        let mut runs: Vec<(String, Ink)> = Vec::new();
        for x in 1..SIDE - 1 {
            let cell = grid.get(x, 0).unwrap();
            let c = letters(&known).find(|&c| shape(c).unwrap().index == cell.glyph);
            match runs.last_mut() {
                Some((run, ink)) if *ink == cell.ink => run.push(c.unwrap()),
                _ => runs.push((c.unwrap().to_string(), cell.ink)),
            }
        }
        runs
    }

    fn runs(expected: &[(&str, Ink)]) -> Vec<(String, Ink)> {
        expected
            .iter()
            .map(|&(t, ink)| (t.to_owned(), ink))
            .collect()
    }

    #[test]
    fn counts_dim_their_leading_zeros() {
        for (count, line, zeros, digits) in [
            (3, "─────", "00", "3"),
            (0, "─────", "00", "0"),
            (58, "─────", "0", "58"),
        ] {
            let expected = [
                ("atlas", Ink::CREAM),
                (line, Ink::KHAKI),
                ("★", Ink::CREAM),
                (zeros, Ink::ASH),
                (digits, Ink::GOLD),
            ];
            assert_eq!(top("atlas", Some(count)), runs(&expected), "{count}");
        }
        for (count, line, digits) in [
            (999, "─────", "999"),
            (1_000, "──────", "1k"),
            (1_347, "──────", "1k"),
            (11_023, "─────", "11k"),
        ] {
            let expected = [
                ("atlas", Ink::CREAM),
                (line, Ink::KHAKI),
                ("★", Ink::CREAM),
                (digits, Ink::GOLD),
            ];
            assert_eq!(top("atlas", Some(count)), runs(&expected), "{count}");
        }
    }

    #[test]
    fn long_names_give_up_zeros_first_and_letters_last() {
        for (title, count, name, zeros, digits) in [
            ("tide-tables", 5, "tide-tables★", "0", "5"),
            ("tiny-dungeon", 5, "tiny-dungeon★", "", "5"),
            ("tiny-dungeon", 42, "tiny-dunge…★", "", "42"),
            (
                "a-very-long-repository-name_v2.0",
                5,
                "a-very-long…★",
                "",
                "5",
            ),
            (
                "a-very-long-repository-name_v2.0",
                11_023,
                "a-very-lo…★",
                "",
                "11k",
            ),
        ] {
            let mut expected = runs(&[(name, Ink::CREAM), (zeros, Ink::ASH), (digits, Ink::GOLD)]);
            expected.retain(|(run, _)| !run.is_empty());
            assert_eq!(top(title, Some(count)), expected, "{title} {count}");
        }
        assert_eq!(
            top("fourteen-chars", None),
            runs(&[("fourteen-chars", Ink::CREAM)])
        );
        assert_eq!(
            top("fifteen-letters", None),
            runs(&[("fifteen-lette…", Ink::CREAM)])
        );
        top("fourteen-chars", Some(u32::MAX));
    }

    #[test]
    fn names_with_signs_are_written_as_they_are() {
        for name in ["C#", "Objective-C++"] {
            assert_eq!(top(name, None)[0], (name.to_owned(), Ink::CREAM));
        }
    }
}
