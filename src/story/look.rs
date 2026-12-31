//! What chance gives a fight, which its days do not know of: how the foe looks this time, how mighty it
//! seems, and what it leaves. Nothing here changes who wins.

use super::fight::Chapter;
use crate::noise::noise;

/// The streaks from which a foe looks mightier.
const STREAKS: [u32; 4] = [7, 30, 100, 365];

/// Of a hundred pieces, how many are legendary and how many rare for each might; the others are common.
const LUCK: [(f64, f64); 5] = [(3., 22.), (5., 27.), (8., 32.), (12., 38.), (20., 45.)];

/// How many colours, besides its own, a foe may come in.
pub const COATS: usize = 6;

/// How many pieces there are of each rarity.
pub const COMMON: usize = 8;
pub const RARE: usize = 8;
pub const LEGENDARY: usize = 4;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Look {
    /// None for the foe as its file has it.
    pub variant: Option<Variant>,
    /// How strong the aura of the foe is, from 0 to 4.
    pub might: usize,
    /// What the foe leaves when it falls, the best place first.
    pub loot: Vec<Loot>,
}

/// How a foe differs from its file: in all three at once.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Variant {
    /// Below [`COATS`].
    pub coat: usize,
    pub more: Trait,
    pub manner: Manner,
}

/// Something small that a foe has more.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Trait {
    Crown,
    Horns,
    Wings,
    Scar,
    Shadow,
    Flame,
    Arms,
    Brood,
}

impl Trait {
    pub const ALL: [Trait; 8] = [
        Trait::Crown,
        Trait::Horns,
        Trait::Wings,
        Trait::Scar,
        Trait::Shadow,
        Trait::Flame,
        Trait::Arms,
        Trait::Brood,
    ];
}

/// How a foe takes a blow. What it throws when it answers goes with it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Manner {
    Leaps,
    Reels,
    Flares,
    Sheds,
}

impl Manner {
    pub const ALL: [Manner; 4] = [Manner::Leaps, Manner::Reels, Manner::Flares, Manner::Sheds];
}

/// A piece of loot, by its position among those of its rarity.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Loot {
    Common(usize),
    Rare(usize),
    Legendary(usize),
}

impl Look {
    /// The look of the fight of a `turn`. `seed` stands for the person, the day and the turn.
    pub fn new(seed: i64, turn: u64, streak: u32, chapter: Chapter) -> Look {
        let chance = Chance { seed, turn };
        let might = STREAKS.iter().filter(|&&days| streak >= days).count();
        // The foe is plain in a third of the games: two in three of the even turns, so never twice running.
        let is_plain = turn % 2 == 0 && noise(seed, 0) < 2. / 3.;
        let variant = (!is_plain).then(|| Variant {
            coat: chance.coat(1),
            more: Trait::ALL[chance.any(2, Trait::ALL.len())],
            manner: Manner::ALL[chance.any(3, Manner::ALL.len())],
        });
        let pieces = match chapter {
            Chapter::Triumph => 3,
            // Whatever the turn: if some had less loot than others, so would the pieces of those turns.
            Chapter::Victory => usize::from(noise(seed, 4) >= 1. / 3.),
            Chapter::Retreat | Chapter::Rest => 0,
        };
        Look {
            variant,
            might,
            loot: chance.loot(pieces, LUCK[might]),
        }
    }
}

/// The draws of a game, each with its own number.
struct Chance {
    seed: i64,
    turn: u64,
}

impl Chance {
    /// Any of `count` options, as likely as the others.
    fn any(&self, draw: u32, count: usize) -> usize {
        (noise(self.seed, draw) * count as f64) as usize
    }

    /// The coat of a variant, never that of the turn before: each turn out of three has its own coats. Out of
    /// two it would not do, as the plain foe takes even turns alone, and some coats would be rarer.
    fn coat(&self, draw: u32) -> usize {
        3 * self.any(draw, COATS / 3) + (self.turn % 3) as usize
    }

    /// One of `count` options, an even number. The even turns have half of them and the odd ones the other
    /// half, so that it is never that of the turn before, whichever day that was.
    fn one_of(&self, draw: u32, count: usize) -> usize {
        2 * self.any(draw, count / 2) + (self.turn % 2) as usize
    }

    /// So many pieces, all different. Only the first may be legendary: one is enough for an altar.
    fn loot(&self, pieces: usize, (legendary, rare): (f64, f64)) -> Vec<Loot> {
        let mut loot = Vec::new();
        for piece in 0..pieces as u32 {
            let luck = noise(self.seed, 5 + piece * 2) * 100.;
            let which = |count| self.one_of(6 + piece * 2, count);
            let next = |one: usize, count| (one + 2) % count;
            let mut one = match luck {
                _ if luck < legendary && piece == 0 => Loot::Legendary(which(LEGENDARY)),
                _ if luck < legendary + rare => Loot::Rare(which(RARE)),
                _ => Loot::Common(which(COMMON)),
            };
            while loot.contains(&one) {
                one = match one {
                    Loot::Common(one) => Loot::Common(next(one, COMMON)),
                    Loot::Rare(one) => Loot::Rare(next(one, RARE)),
                    Loot::Legendary(one) => Loot::Legendary(next(one, LEGENDARY)),
                };
            }
            loot.push(one);
        }
        loot
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{BTreeMap, BTreeSet};

    /// Enough of them that a share is right within two hundredths.
    const TURNS: u64 = 20_000;

    /// The looks of a person, a turn after the other, each with a seed as far from the next as two
    /// hashes are.
    fn looks(streak: u32, chapter: Chapter) -> impl Iterator<Item = Look> {
        let seed = |turn| (noise(turn as i64, 77) * f64::from(u32::MAX)) as i64;
        (0..TURNS).map(move |turn| Look::new(seed(turn), turn, streak, chapter))
    }

    fn share(count: usize) -> f64 {
        count as f64 / TURNS as f64
    }

    #[test]
    fn a_foe_grows_mightier_at_each_border_of_the_streak() {
        for (streak, might) in [
            (0, 0),
            (6, 0),
            (7, 1),
            (29, 1),
            (30, 2),
            (99, 2),
            (100, 3),
            (364, 3),
            (365, 4),
            (u32::MAX, 4),
        ] {
            let look = Look::new(5, 5, streak, Chapter::Victory);
            assert_eq!(look.might, might, "{streak}");
        }
    }

    #[test]
    fn no_look_is_that_of_the_turn_before() {
        for chapter in [Chapter::Triumph, Chapter::Victory] {
            let looks: Vec<Look> = looks(0, chapter).collect();
            for (turn, pair) in looks.windows(2).enumerate() {
                let (one, next) = (&pair[0], &pair[1]);
                assert!(one.variant.is_some() || next.variant.is_some(), "{turn}");
                if let (Some(one), Some(next)) = (one.variant, next.variant) {
                    assert_ne!(one.coat, next.coat, "{turn}");
                }
                assert!(
                    !one.loot.iter().any(|one| next.loot.contains(one)),
                    "{turn}"
                );
            }
        }
    }

    #[test]
    fn the_plain_foe_is_the_most_frequent_and_every_variant_comes_as_often() {
        let mut seen: BTreeMap<Option<Variant>, usize> = BTreeMap::new();
        for look in looks(0, Chapter::Victory) {
            *seen.entry(look.variant).or_default() += 1;
        }
        let plain = seen.remove(&None).unwrap();
        assert!((share(plain) - 1. / 3.).abs() < 0.02, "{plain}");
        assert_eq!(seen.len(), COATS * Trait::ALL.len() * Manner::ALL.len());
        // How often each option comes, of all the variants.
        let shares = |option: fn(&Variant) -> usize, count: usize| {
            let mut found = vec![0; count];
            for (variant, times) in &seen {
                found[option(variant.as_ref().unwrap())] += times;
            }
            let variants = seen.values().sum::<usize>() as f64;
            for times in found {
                assert!(
                    (times as f64 / variants * count as f64 - 1.).abs() < 0.1,
                    "{times}"
                );
            }
        };
        shares(|variant| variant.coat, COATS);
        shares(|variant| variant.more as usize, Trait::ALL.len());
        shares(|variant| variant.manner as usize, Manner::ALL.len());
    }

    #[test]
    fn a_long_streak_makes_the_better_pieces_likelier() {
        let mut before = (1., 0., 0.);
        for (streak, (legendary, rare)) in [0, 7, 30, 100, 365].into_iter().zip(LUCK) {
            let (mut found, mut pieces) = ([0; 3], BTreeSet::new());
            for look in looks(streak, Chapter::Triumph) {
                assert_eq!(look.loot.len(), 3);
                found[match look.loot[0] {
                    Loot::Common(_) => 0,
                    Loot::Rare(_) => 1,
                    Loot::Legendary(_) => 2,
                }] += 1;
                let others = &look.loot[1..];
                assert!(!others.iter().any(|one| matches!(one, Loot::Legendary(_))));
                pieces.extend(look.loot);
            }
            let [common, rares, legends] = found.map(share);
            println!("{streak}: {common:.3} {rares:.3} {legends:.3}");
            assert!((legends - legendary / 100.).abs() < 0.02, "{streak}");
            assert!((rares - rare / 100.).abs() < 0.02, "{streak}");
            assert!(common < before.0 && rares > before.1 && legends > before.2);
            before = (common, rares, legends);
            assert_eq!(pieces.len(), COMMON + RARE + LEGENDARY);
        }
    }

    #[test]
    fn every_piece_comes_as_often_as_the_others_of_its_rarity() {
        for chapter in [Chapter::Victory, Chapter::Triumph] {
            let mut found: BTreeMap<Loot, usize> = BTreeMap::new();
            for piece in looks(365, chapter).flat_map(|look| look.loot) {
                *found.entry(piece).or_default() += 1;
            }
            let rarity = |piece: &Loot| std::mem::discriminant(piece);
            for (piece, &times) in &found {
                let alike = found
                    .iter()
                    .filter(|(other, _)| rarity(other) == rarity(piece));
                let (count, all) = alike.fold((0, 0), |(n, sum), (_, times)| (n + 1, sum + times));
                let share = (times * count) as f64 / all as f64;
                assert!(
                    (share - 1.).abs() < 0.15,
                    "{chapter:?}, {piece:?}: {share:.2}"
                );
            }
        }
    }

    #[test]
    fn a_victory_leaves_one_piece_two_times_in_three_and_a_retreat_none() {
        let left = |chapter| looks(0, chapter).map(|look| look.loot.len()).sum();
        assert!((share(left(Chapter::Victory)) - 2. / 3.).abs() < 0.02);
        assert_eq!((left(Chapter::Retreat), left(Chapter::Rest)), (0, 0));
    }
}
