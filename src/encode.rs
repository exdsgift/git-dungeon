//! Writes the moments of a loop as a GIF.

use crate::grid::Grid;
use crate::phosphor::{PICTURE, Screen};
use std::borrow::Cow;

type Rgb = [u8; 3];

/// How long a moment lasts, in centiseconds.
pub const MOMENT: u16 = 10;
/// The last place of the palette, for the pixels a frame leaves as they were.
const CLEAR: u8 = 255;
/// The place of pure black, the colour of the unlit glass.
const BLACK: u8 = 254;
/// How much further than the best colour of the palette, as a squared distance, what is shown may be
/// from the true one. With more, a whole area leans to one side.
const UNSEEN: u32 = 8;

/// Encodes the screens, each as its moments, one after the other as a GIF that repeats forever. There
/// is at least one moment. Equal moments in a row become one longer frame. The first frame is whole;
/// each later one holds only the box round the pixels that changed as far as one can see, and leaves
/// the rest of the picture standing.
pub fn encode(screens: &[Vec<Grid>]) -> Result<Vec<u8>, gif::EncodingError> {
    // What is shown and for how long.
    let mut shown: Vec<(&Grid, u16)> = Vec::new();
    for grid in screens.iter().flatten() {
        match shown.last_mut() {
            Some((last, delay)) if *last == grid => *delay = delay.saturating_add(MOMENT),
            _ => shown.push((grid, MOMENT)),
        }
    }

    let screen = Screen::new();
    let palette = palette(&screen, screens.iter().flat_map(|moments| some(moments)));
    let mut places = vec![None; SHADES];
    let mut place = |colour| {
        // Another dark colour may be nearer to the middle of black's shade than black itself.
        if colour == [0; 3] {
            return BLACK;
        }
        let shade = shade(colour);
        *places[shade].get_or_insert_with(|| nearest(&palette, middle(shade)) as u8)
    };

    let side = PICTURE as u16;
    let mut encoder = gif::Encoder::new(Vec::new(), side, side, palette.as_flattened())?;
    encoder.set_repeat(gif::Repeat::Infinite)?;
    // One picture at a time: all those of a game would take hundreds of megabytes.
    let mut before = vec![CLEAR; PICTURE * PICTURE];
    for (grid, delay) in shown {
        let lit = screen.shine(grid).into_iter().zip(&before);
        let now = lit.map(|(colour, &was)| {
            let best = place(colour);
            // What is shown, not the colour it stood for: so small changes never add up.
            let [shown, other] = [was, best].map(|place| palette[usize::from(place)]);
            if was != CLEAR && is_as_good(shown, other, colour) {
                was
            } else {
                best
            }
        });
        let now: Vec<u8> = now.collect();
        let [left, top, width, height] = changed_box(&before, &now);
        let mut buffer = Vec::with_capacity(width * height);
        for y in top..top + height {
            let row = y * PICTURE + left..y * PICTURE + left + width;
            let both = now[row.clone()].iter().zip(&before[row]);
            buffer.extend(both.map(|(now, before)| if now == before { CLEAR } else { *now }));
        }
        encoder.write_frame(&gif::Frame {
            delay,
            dispose: gif::DisposalMethod::Keep,
            transparent: Some(CLEAR),
            left: left as u16,
            top: top as u16,
            width: width as u16,
            height: height as u16,
            buffer: Cow::Owned(buffer),
            ..gif::Frame::default()
        })?;
        before = now;
    }
    encoder.into_inner()
}

/// Whether nobody sees that `shown` stands for `colour` in place of `best`. It is never off by more
/// than half the brightness, so black and the faintest glow do not pass for each other.
fn is_as_good(shown: Rgb, best: Rgb, colour: Rgb) -> bool {
    let brightest = colour.into_iter().fold(0, u8::max);
    let mut channels = shown.iter().zip(colour);
    channels.all(|(s, c)| s.abs_diff(c) <= brightest / 2)
        && distance(shown, colour) <= distance(best, colour) + UNSEEN
}

/// The box [left, top, width, height] round the pixels that differ; one pixel if none do, since a
/// GIF frame cannot be empty.
fn changed_box(before: &[u8], now: &[u8]) -> [usize; 4] {
    let (mut x0, mut y0, mut x1, mut y1) = (PICTURE, PICTURE, 0, 0);
    for at in (0..now.len()).filter(|&at| now[at] != before[at]) {
        let (x, y) = (at % PICTURE, at / PICTURE);
        (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x), y1.max(y));
    }
    if x0 > x1 {
        [0, 0, 1, 1]
    } else {
        [x0, y0, x1 + 1 - x0, y1 + 1 - y0]
    }
}

/// How many shades there are: colours are told apart by the upper six bits of each channel.
const SHADES: usize = 1 << 18;

fn shade(colour: Rgb) -> usize {
    let bits = |shade, &c| shade << 6 | usize::from(c >> 2);
    colour.iter().fold(0, bits)
}

/// The colour in the middle of a shade.
fn middle(shade: usize) -> Rgb {
    [12, 6, 0].map(|channel| (shade >> channel & 63) as u8 * 4 + 2)
}

/// The squared distance between two colours.
fn distance(a: Rgb, b: Rgb) -> u32 {
    let channels = a.iter().zip(b);
    channels.map(|(a, b)| u32::from(a.abs_diff(b)).pow(2)).sum()
}

/// The place in the palette of the colour nearest to `colour`, the first one among equals.
fn nearest(palette: &[Rgb], colour: Rgb) -> usize {
    (0..palette.len())
        .min_by_key(|&at| distance(palette[at], colour))
        .expect("a palette has colours")
}

/// A colour and how many pixels it counts for.
type Counted = (Rgb, u32);

fn weight(colours: &[Counted]) -> u32 {
    colours.iter().map(|(_, count)| count).sum()
}

fn mean(colours: &[Counted]) -> Rgb {
    let weight = weight(colours);
    std::array::from_fn(|c| {
        let sum: u32 = colours.iter().map(|(rgb, n)| u32::from(rgb[c]) * n).sum();
        ((sum + weight / 2) / weight) as u8
    })
}

/// About six of the different pictures of a screen, spread over it: enough to know its colours.
fn some(moments: &[Grid]) -> impl Iterator<Item = &Grid> {
    let mut grids: Vec<&Grid> = Vec::new();
    for grid in moments {
        if !grids.contains(&grid) {
            grids.push(grid);
        }
    }
    let step = (grids.len() / 6).max(1);
    grids.into_iter().step_by(step)
}

/// The 256 colours of the GIF, chosen on every other row of these pictures.
fn palette<'a>(screen: &Screen, grids: impl Iterator<Item = &'a Grid>) -> Vec<Rgb> {
    // No shade counts for more pixels than this, or the large areas would leave no colours to a
    // small green or violet creature.
    const MOST: u32 = 30;
    let mut counts = vec![0; SHADES];
    for grid in grids {
        for &colour in screen.shine(grid).chunks(PICTURE).step_by(2).flatten() {
            let count: &mut u32 = &mut counts[shade(colour)];
            *count = MOST.min(*count + 1);
        }
    }
    let counted = (0..SHADES).filter(|&shade| counts[shade] > 0);
    let mut boxes: Vec<Vec<Counted>> = vec![
        counted
            .map(|shade| (middle(shade), counts[shade]))
            .collect(),
    ];

    // Median cut: the box with the most pixels is halved across its longest side.
    while boxes.len() < usize::from(BLACK) {
        let divisible = (0..boxes.len()).filter(|&at| boxes[at].len() > 1);
        let Some(most) = divisible.max_by_key(|&at| weight(&boxes[at])) else {
            break;
        };
        let mut lower = boxes.swap_remove(most);
        let length = |c: &usize| {
            let values = || lower.iter().map(|(rgb, _)| rgb[*c]);
            values().max().unwrap_or(0) - values().min().unwrap_or(0)
        };
        let side = (0..3).max_by_key(length).unwrap_or(0);
        lower.sort_by_key(|(rgb, _)| rgb[side]);
        let (half, mut sum) = (weight(&lower) / 2, 0);
        let below = lower.iter().take_while(|(_, count)| {
            sum += count;
            sum <= half
        });
        let cut = below.count().max(1);
        let upper = lower.split_off(cut);
        boxes.extend([lower, upper]);
    }
    let mut palette: Vec<Rgb> = boxes.iter().map(|colours| mean(colours)).collect();

    // A box may hold colours that are nearer to another's mean; a few rounds put them there.
    for _ in 0..4 {
        let mut near = vec![Vec::new(); palette.len()];
        for &colour in boxes.iter().flatten() {
            near[nearest(&palette, colour.0)].push(colour);
        }
        near.retain(|colours| !colours.is_empty());
        palette = near.iter().map(|colours| mean(colours)).collect();
    }
    // At most `BLACK` colours are taken; the places left, `BLACK` and `CLEAR` among them, are black.
    palette.resize(usize::from(CLEAR) + 1, [0; 3]);
    palette
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::palette::Ink;

    /// A mostly dark screen with a letter in its middle.
    fn letter(c: char, ink: Ink) -> Grid {
        let mut grid = Grid::new();
        grid.say(1, 0, "atlas ─────────", Ink::KHAKI, Ink::BLACK);
        grid.put(8, 8, c, ink, Ink::BLACK);
        grid
    }

    /// The size and the frames of a GIF, checked to repeat forever.
    fn decode(gif: &[u8]) -> (usize, usize, Vec<gif::Frame<'static>>, Vec<u8>) {
        let mut decoder = gif::DecodeOptions::new().read_info(gif).unwrap();
        let mut frames = Vec::new();
        while let Some(frame) = decoder.read_next_frame().unwrap() {
            frames.push(frame.clone());
        }
        assert_eq!(decoder.repeat(), gif::Repeat::Infinite);
        let palette = decoder.global_palette().unwrap().to_vec();
        let (width, height) = (decoder.width(), decoder.height());
        (width.into(), height.into(), frames, palette)
    }

    /// Lays a frame over what is shown.
    fn lay(frame: &gif::Frame, palette: &[u8], shown: &mut [Rgb]) {
        let (left, top) = (usize::from(frame.left), usize::from(frame.top));
        for (at, &index) in frame.buffer.iter().enumerate() {
            if frame.transparent != Some(index) {
                let (x, y) = (at % usize::from(frame.width), at / usize::from(frame.width));
                let colour = &palette[usize::from(index) * 3..][..3];
                shown[(top + y) * PICTURE + left + x].copy_from_slice(colour);
            }
        }
    }

    /// The mean colour of a cell, which is what the eye sees of its dots.
    fn glow(picture: &[Rgb], cell: usize) -> [f64; 3] {
        let (size, mut sum) = (PICTURE / 16, [0.0; 3]);
        for y in 0..size {
            let start = (cell / 16 * size + y) * PICTURE + cell % 16 * size;
            for colour in &picture[start..start + size] {
                for (sum, &c) in sum.iter_mut().zip(colour) {
                    *sum += f64::from(c) / (size * size) as f64;
                }
            }
        }
        sum
    }

    /// Text, hatching and water, one moment of the wave.
    fn shore(wave: &str) -> Grid {
        let mut grid = letter('⚇', Ink::GREEN);
        grid.say(2, 2, "HP 12 ♥♥♥", Ink::PINK, Ink::BLACK);
        for y in 4..7 {
            grid.say(2, y, "▄▄▄▄▄", Ink::STONE, Ink::KHAKI);
            grid.say(8, y, "🮌🮌🮌🮎🮎🮎", Ink::DUSK, Ink::BLACK);
        }
        grid.say(1, 11, "⬓⬓⬓⬓⬓⬓⬓⬓⬓⬓⬓⬓⬓⬓", Ink::INDIGO, Ink::BLACK);
        grid.say(1, 12, "⬓⬓⬓⬓⬓⬓⬓⬓⬓⬓⬓⬓⬓⬓", Ink::BLUE, Ink::INDIGO);
        for y in 13..15 {
            grid.say(1, y, &" ".repeat(14), Ink::BLUE, Ink::BLUE);
        }
        grid.say(5, 13, wave, Ink::ICE, Ink::BLUE);
        grid
    }

    #[test]
    fn still_moments_become_one_longer_frame() {
        let (a, b) = (letter('A', Ink::PINK), letter('B', Ink::PINK));
        let gif = encode(&[vec![a.clone(), a.clone(), a, b]]).unwrap();
        let (width, height, frames, _) = decode(&gif);
        assert_eq!((width, height), (PICTURE, PICTURE));
        assert_eq!(frames.iter().map(|f| f.delay).collect::<Vec<_>>(), [30, 10]);
    }

    #[test]
    fn later_frames_hold_only_what_changed() {
        let gif = encode(&[vec![letter('A', Ink::PINK), letter('B', Ink::PINK)]]).unwrap();
        let (_, _, frames, _) = decode(&gif);
        let size = |f: &gif::Frame| (usize::from(f.width), usize::from(f.height));
        assert_eq!(size(&frames[0]), (PICTURE, PICTURE));
        let (width, height) = size(&frames[1]);
        assert!(width < 200 && height < 200, "{width} × {height}");
    }

    #[test]
    fn the_same_frames_give_the_same_bytes() {
        let frames = [vec![letter('A', Ink::PINK)], vec![letter('B', Ink::GREEN)]];
        assert_eq!(encode(&frames).unwrap(), encode(&frames).unwrap());
    }

    #[test]
    fn the_frames_laid_over_each_other_look_like_the_screen() {
        // Two small creatures, violet and green, come back in turn among large areas.
        let [a, b] = [Ink::VIOLET, Ink::GREEN].map(|ink| {
            let mut grid = letter('⚇', ink);
            for (y, ink) in [Ink::BLUE, Ink::CLAY, Ink::TEAL, Ink::WOOD]
                .iter()
                .enumerate()
            {
                for line in 0..3 {
                    grid.say(1, 1 + y as i32 * 4 + line, "▙▤ ▙▤ ▙▤ ▙▤ ▙▤", *ink, Ink::ASH);
                }
            }
            grid
        });
        let moments = [a.clone(), b.clone(), a, b];
        let (_, _, frames, palette) = decode(&encode(&[moments.to_vec()]).unwrap());
        assert_eq!(frames.len(), moments.len());
        let mut shown = vec![[0; 3]; PICTURE * PICTURE];
        for (frame, moment) in frames.iter().zip(&moments) {
            lay(frame, &palette, &mut shown);
            let wanted = Screen::new().shine(moment);
            for cell in 0..256 {
                let (got, wanted) = (glow(&shown, cell), glow(&wanted, cell));
                let far = got.iter().zip(&wanted).any(|(g, w)| (g - w).abs() > 4.0);
                assert!(!far, "cell {cell}: {got:?} for {wanted:?}");
            }
        }
    }

    #[test]
    fn what_nobody_sees_is_not_written_and_never_adds_up() {
        // Dots come one by one round a letter that stays as it is, and light it more and more.
        let mut moments = vec![letter('A', Ink::STONE)];
        for (x, y) in (0..25).step_by(2).map(|n| (6 + n % 5, 6 + n / 5)) {
            let mut grid = moments[moments.len() - 1].clone();
            if (x, y) != (8, 8) {
                grid.put(x, y, '·', Ink::CREAM, Ink::BLACK);
            }
            moments.push(grid);
        }
        moments.dedup_by(|a, b| a == b);
        let (_, _, frames, flat) = decode(&encode(std::slice::from_ref(&moments)).unwrap());
        assert_eq!(frames.len(), moments.len());
        let palette: Vec<Rgb> = flat.chunks(3).map(|c| [c[0], c[1], c[2]]).collect();

        let screen = Screen::new();
        let (first, mut left_out) = (screen.shine(&moments[0]), 0);
        let mut shown = vec![[0; 3]; PICTURE * PICTURE];
        let mut nearests = vec![None; SHADES];
        for (frame, moment) in frames.iter().zip(&moments) {
            lay(frame, &flat, &mut shown);
            for (at, (&shown, colour)) in shown.iter().zip(screen.shine(moment)).enumerate() {
                let shade = shade(colour);
                let best = *nearests[shade]
                    .get_or_insert_with(|| palette[nearest(&palette, middle(shade))]);
                if shown != best {
                    left_out += usize::from(colour != first[at]);
                    // Plain numbers, so that a looser rule fails here.
                    let off = |from: Rgb| -> i32 {
                        let channels = from.iter().zip(colour);
                        channels
                            .map(|(&f, c)| (i32::from(f) - i32::from(c)).pow(2))
                            .sum()
                    };
                    assert!(
                        off(shown) <= off(best) + 8 && off(shown) <= 200,
                        "pixel {at}: {shown:?} for {colour:?}, best {best:?}"
                    );
                }
                // The darkest glow and black are told apart.
                assert!(colour != [0; 3] || shown == [0; 3], "pixel {at}: {shown:?}");
            }
        }
        assert!(left_out > 0);

        // A lit wall stands still while a dot comes beside it: its light changes, by too little.
        let mut wall = letter('A', Ink::STONE);
        wall.say(6, 8, "███", Ink::STONE, Ink::BLACK);
        let mut dot = wall.clone();
        dot.put(9, 8, '·', Ink::STONE, Ink::BLACK);
        let lights = [&wall, &dot].map(|grid| screen.shine(grid));
        let (_, _, frames, flat) = decode(&encode(&[vec![wall, dot]]).unwrap());
        let palette: Vec<Rgb> = flat.chunks(3).map(|c| [c[0], c[1], c[2]]).collect();
        let mut before = vec![[0; 3]; PICTURE * PICTURE];
        lay(&frames[0], &flat, &mut before);
        let mut after = before.clone();
        lay(&frames[1], &flat, &mut after);
        let on_wall = (330..350).flat_map(|y| (250..350).map(move |x| y * PICTURE + x));
        let mut has_other_place = false;
        for at in on_wall {
            let [was, is] = [0, 1].map(|n| nearest(&palette, middle(shade(lights[n][at]))));
            has_other_place |= was != is;
            assert_eq!(before[at], after[at], "pixel {at}");
        }
        assert!(has_other_place);
    }

    #[test]
    fn every_screen_has_its_own_colours_however_short() {
        let screen = |ink, many| {
            let moments = (0..many).map(|n: i32| {
                let mut grid = letter('⚇', ink);
                grid.say(1, 4, &n.to_string(), ink, Ink::BLACK);
                grid
            });
            moments.collect::<Vec<_>>()
        };
        // Three different pictures among three hundred, as those of the map in a game.
        let game = [
            screen(Ink::BLUE, 113),
            screen(Ink::GREEN, 3),
            screen(Ink::BLUE, 187),
        ];
        let tube = Screen::new();
        let palette = palette(&tube, game.iter().flat_map(|moments| some(moments)));
        let green = |&[r, g, b]: &Rgb| i32::from(g) - i32::from(r.max(b));
        let brightest = tube.shine(&game[1][0]).into_iter().max_by_key(green);
        let brightest = brightest.unwrap();
        let near = palette[nearest(&palette, brightest)];
        let is_near = |(near, c): (&u8, u8)| near.abs_diff(c) <= 12;
        assert!(
            near.iter().zip(brightest).all(is_near),
            "{near:?} for {brightest:?}"
        );
    }

    #[test]
    fn the_unlit_glass_stays_black() {
        let (_, _, frames, palette) = decode(&encode(&[vec![shore("≈"), shore("~")]]).unwrap());
        let last = PICTURE - 1;
        for (x, y) in [(0, 0), (last, 0), (0, last), (last, last)] {
            let index = usize::from(frames[0].buffer[y * PICTURE + x]);
            assert_eq!(palette[index * 3..][..3], [0, 0, 0], "corner {x}, {y}");
        }
    }

    #[test]
    #[ignore = "draws out/phosphor.gif, to be looked at"]
    fn a_picture_of_text_hatching_and_water() {
        let gif = encode(&[vec![shore("≈"), shore("~")]]).unwrap();
        std::fs::create_dir_all("out").unwrap();
        std::fs::write("out/phosphor.gif", gif).unwrap();
    }
}
