//! The shape of a hanging rope: a chain of stiff links from its anchor to the character.

use crate::angle::Angle;
use crate::fixed::Fixed;
use crate::vector::Vector;

pub const LINK_LENGTH: Fixed = Fixed::from_pixels(LINK_PIXELS);
const LINK_PIXELS: i32 = 8;
/// A rope cannot have more links than this.
const MAX_LINKS: usize = 64;

/// One link. Its direction is that of the link before it plus its own bend.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Link {
    pub bend: Angle,
    /// Not 0 if the rope lies round land at the end of this link. The sign tells which way the
    /// character swung when that happened, and so which way unwinds it.
    pub wrap: Angle,
}

/// A rope between an anchor in the land and a character.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Chain {
    pub anchor: Vector,
    pub length: Fixed,
    /// The last one is usually shorter than the others: it ends at the character.
    pub links: Vec<Link>,
}

/// The point the character swings round: the last wrap, or the anchor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pivot {
    /// The first link that swings freely.
    pub link: usize,
    pub point: Vector,
    /// The direction of the rope up to here.
    pub angle: Angle,
    /// How far from here the character hangs.
    pub radius: Fixed,
}

impl Pivot {
    /// The end of the rope if its free part points along `angle`.
    pub fn swung_to(&self, angle: Angle) -> Vector {
        let across = angle.sin().scaled_by(self.radius);
        let along = angle.cos().scaled_by(self.radius);
        self.point + Vector::new(across, -along)
    }

    /// The end of the `count`th free link from here if the free part points along `angle`.
    pub fn link_end(&self, angle: Angle, count: usize) -> Vector {
        self.point + rope_direction(angle).times(count as i32 * LINK_PIXELS)
    }
}

/// One pixel along a rope of the given angle. 0 points up; the angle grows clockwise.
fn rope_direction(angle: Angle) -> Vector {
    Vector::new(angle.sin(), -angle.cos())
}

/// How many links a rope of this length needs, if it can exist at all.
fn links_needed(length: Fixed) -> Option<usize> {
    let count = (length.pixel() / LINK_PIXELS) as usize + 1;
    (count <= MAX_LINKS).then_some(count)
}

impl Chain {
    /// A straight rope.
    pub fn straight(anchor: Vector, length: Fixed, angle: Angle) -> Option<Chain> {
        let mut links = vec![Link::default(); links_needed(length)?];
        links[0].bend = angle;
        Some(Chain { anchor, length, links })
    }

    pub fn pivot(&self) -> Pivot {
        let before_last = &self.links[..self.links.len() - 1];
        let last_wrap = before_last.iter().rposition(|link| link.wrap != Angle::ZERO);
        let link = last_wrap.map_or(0, |wrapped| wrapped + 1);
        let (point, angle) = self.follow(link);
        let radius = self.length - LINK_LENGTH.times(link as i32);
        Pivot { link, point, angle, radius }
    }

    /// The joints of the part that lies still, from the anchor to the pivot. From there the rope is
    /// straight.
    pub fn joints_to_pivot(&self) -> Vec<Vector> {
        (0..=self.pivot().link).map(|link| self.follow(link).0).collect()
    }

    /// The anchor and all points between two links, but not the end of the last link.
    pub fn points_before_end(&self) -> impl Iterator<Item = Vector> + '_ {
        (0..self.links.len()).map(|count| self.follow(count).0)
    }

    /// The direction of the last link: all bends together.
    pub fn end_angle(&self) -> Angle {
        self.follow(self.links.len()).1
    }

    /// Where `count` links lead from the anchor, and the direction of the last of them.
    fn follow(&self, count: usize) -> (Vector, Angle) {
        self.links[..count].iter().fold((self.anchor, Angle::ZERO), |(point, angle), link| {
            let angle = angle + link.bend;
            (point + rope_direction(angle).times(LINK_PIXELS), angle)
        })
    }

    /// The same rope made longer or shorter at the character's end, and where that end is then.
    /// `None` if there cannot be such a rope.
    pub fn resized(&self, length: Fixed) -> Option<(Chain, Vector)> {
        // A growing rope is too long for its links for a moment: the last one leads all the way to
        // the new end before links are added.
        let needed = links_needed(length)?;
        let links_to_end = if length >= self.length { self.links.len() } else { needed };
        let full_links = links_to_end - 1;
        let (last_link_start, angle) = self.follow(full_links);
        let rest = length - LINK_LENGTH.times(full_links as i32);
        let end_angle = angle + self.links[full_links].bend;
        let end = last_link_start + rope_direction(end_angle).scaled_by(rest);

        let mut links = self.links.clone();
        links.resize(needed, Link::default());
        Some((Chain { anchor: self.anchor, length, links }, end))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DOWN: Angle = Angle::HALF_TURN;

    fn hanging(pixels: i32) -> Chain {
        let anchor = Vector::ZERO.offset_pixels(500, 100);
        Chain::straight(anchor, Fixed::from_pixels(pixels), DOWN).unwrap()
    }

    #[test]
    fn a_rope_has_a_link_for_every_eight_pixels_begun() {
        assert_eq!(hanging(10).links.len(), 2);
        assert_eq!(hanging(15).links.len(), 2);
        assert_eq!(hanging(16).links.len(), 3);
        assert_eq!(hanging(462).links.len(), 58);
        assert!(Chain::straight(Vector::ZERO, Fixed::from_pixels(511), DOWN).is_some());
        assert!(Chain::straight(Vector::ZERO, Fixed::from_pixels(512), DOWN).is_none());
    }

    #[test]
    fn a_straight_rope_swings_round_its_anchor() {
        let rope = hanging(100);
        let pivot = rope.pivot();
        assert_eq!((pivot.link, pivot.point, pivot.radius), (0, rope.anchor, rope.length));
        assert_eq!(pivot.swung_to(DOWN), rope.anchor.offset_pixels(0, 100));
    }

    #[test]
    fn a_wrapped_rope_swings_round_the_wrap() {
        let mut rope = hanging(100);
        rope.links[2].wrap = Angle::from_units(-5);
        rope.links[3].bend = Angle::QUARTER_TURN;
        let pivot = rope.pivot();
        assert_eq!((pivot.link, pivot.angle), (3, DOWN));
        assert_eq!(pivot.point, rope.anchor.offset_pixels(0, 24));
        assert_eq!(pivot.radius, Fixed::from_pixels(76));
        assert_eq!(rope.end_angle(), DOWN + Angle::QUARTER_TURN);
    }

    #[test]
    fn a_wrap_at_the_last_link_does_not_count() {
        let mut rope = hanging(10);
        rope.links[1].wrap = Angle::from_units(5);
        assert_eq!(rope.pivot().link, 0);
    }

    #[test]
    fn resizing_moves_the_end_along_the_rope() {
        let (longer, end) = hanging(14).resized(Fixed::from_pixels(18)).unwrap();
        assert_eq!((longer.links.len(), end), (3, longer.anchor.offset_pixels(0, 18)));
        let (shorter, end) = hanging(18).resized(Fixed::from_pixels(14)).unwrap();
        assert_eq!((shorter.links.len(), end), (2, shorter.anchor.offset_pixels(0, 14)));
        assert_eq!(hanging(510).resized(Fixed::from_pixels(514)), None);
    }
}
