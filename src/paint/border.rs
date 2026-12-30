use crate::grid::Grid;
use crate::palette::Ink;

/// Draws a box of thin lines, given its corner and how many columns and rows it takes.
pub fn border(grid: &mut Grid, (left, top): (i32, i32), (columns, rows): (i32, i32), ink: Ink) {
    let (right, bottom) = (left + columns - 1, top + rows - 1);
    let across = (left..=right).flat_map(|x| [(x, top, '─'), (x, bottom, '─')]);
    let down = (top..=bottom).flat_map(|y| [(left, y, '│'), (right, y, '│')]);
    let corners = [
        (left, top, '┌'),
        (right, top, '┐'),
        (left, bottom, '└'),
        (right, bottom, '┘'),
    ];
    for (x, y, line) in across.chain(down).chain(corners) {
        grid.put(x, y, line, ink, Ink::BLACK);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::paint::tests::cell;

    #[test]
    fn a_border_is_whole_and_empty() {
        let mut grid = Grid::new();
        border(&mut grid, (2, 4), (4, 3), Ink::KHAKI);
        let rows = ["      ", " ┌──┐ ", " │  │ ", " └──┘ ", "      "];
        for (y, row) in (3..).zip(rows) {
            for (x, line) in (1..).zip(row.chars()) {
                let expected = match line {
                    ' ' => Grid::new().get(x, y),
                    _ => cell(line, Ink::KHAKI, Ink::BLACK),
                };
                assert_eq!(grid.get(x, y), expected, "{x}, {y}");
            }
        }
    }
}
