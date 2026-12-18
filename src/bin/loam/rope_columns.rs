//! The extra columns of rope runs. Other runs do not have them, and for those the rope is not
//! simulated.

use crate::case::parse_number;
use crate::columns::Row;
use loam::rope::chain::{Chain, Link};
use loam::rope::shot::Shot;
use loam::rope::spring::Spring;
use loam::{Angle, Fixed, RopeGear, Vector};

/// What the two columns with one value per link say when there is no rope.
const NO_LINKS: &str = "-";
const BETWEEN_LINKS: &str = ";";

impl Row<'_> {
    pub fn describes_rope(&self) -> bool {
        self.has("rope_on")
    }

    /// The character's rope gear at the start of the row's frame.
    pub fn rope_gear(&self) -> Result<RopeGear, String> {
        let spring = self.spring()?;
        if !self.describes_rope() {
            return if self.text("state")? == "rope" {
                Err("the case does not describe the rope".to_string())
            } else {
                Ok(RopeGear { spring, ..RopeGear::default() })
            };
        }
        Ok(RopeGear {
            spring,
            shot: Shot {
                direction: Angle::from_units(self.number("shot_dir")?),
                length: self.fixed("shot_tip")?,
                reach: Fixed::from_pixels(self.number("shot_reach")?),
            },
            shot_flying: self.flag("shot_flying")?,
            chain: if self.flag("rope_on")? { Some(self.chain()?) } else { None },
            pushing: self.flag("push")?,
            attached_this_turn: self.flag("rope_attached")?,
            shots_left: self.number("shots_left")?,
        })
    }

    /// Only the cases of the movement tools have these. The rest length is given, the speed carried.
    fn spring(&self) -> Result<Spring, String> {
        Ok(Spring {
            rest: Fixed::from_units(self.number_or("spring_rest", 0)?),
            speed: Fixed::from_units(self.number_or("spring_v", 0)?),
        })
    }

    fn chain(&self) -> Result<Chain, String> {
        let (bends, wraps) = (self.angles("links_bend")?, self.angles("links_mark")?);
        let count = self.number("links")?;
        if count < 1 || bends.len() != count as usize || wraps.len() != bends.len() {
            return Err("not every link has a bend and a mark".to_string());
        }
        Ok(Chain {
            anchor: Vector::new(self.fixed("anchor_x")?, self.fixed("anchor_y")?),
            length: self.fixed("rope_len")?,
            links: bends.into_iter().zip(wraps).map(|(bend, wrap)| Link { bend, wrap }).collect(),
        })
    }

    fn angles(&self, column: &str) -> Result<Vec<Angle>, String> {
        let numbers = self.text(column)?.split(BETWEEN_LINKS);
        numbers.map(|number| parse_number(number).map(Angle::from_units)).collect()
    }
}

/// The value of a rope column, or `None` if `column` is not one.
pub fn rope_value(gear: &RopeGear, column: &str) -> Option<String> {
    let chain = gear.chain.as_ref();
    let number = match column {
        "links_mark" => return Some(per_link(chain, |link| link.wrap)),
        "links_bend" => return Some(per_link(chain, |link| link.bend)),
        "shot_flying" => gear.shot_flying.into(),
        "shot_tip" => gear.shot.length.units(),
        "shot_dir" => gear.shot.direction.units(),
        "shot_reach" => gear.shot.reach.pixel(),
        "shots_left" => gear.shots_left,
        "rope_attached" => gear.attached_this_turn.into(),
        "push" => gear.pushing.into(),
        "rope_on" => chain.is_some().into(),
        "anchor_x" => chain.map_or(0, |chain| chain.anchor.x.units()),
        "anchor_y" => chain.map_or(0, |chain| chain.anchor.y.units()),
        "rope_len" => chain.map_or(0, |chain| chain.length.units()),
        "links" => chain.map_or(0, |chain| chain.links.len() as i32),
        _ => return None,
    };
    Some(number.to_string())
}

fn per_link(chain: Option<&Chain>, angle: impl Fn(&Link) -> Angle) -> String {
    let Some(chain) = chain else {
        return NO_LINKS.to_string();
    };
    let numbers: Vec<String> =
        chain.links.iter().map(|link| angle(link).units().to_string()).collect();
    numbers.join(BETWEEN_LINKS)
}
