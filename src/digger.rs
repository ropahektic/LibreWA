//! The digging tools. The cutter carves its way forward along its aim and takes the character with it;
//! the borer bites the land round the character at random, so that it sinks as it bores. Both hit
//! whoever is beside the tool, and both run for a fixed time.
//!
//! Rules: specs/10-weapons.md, "Block X".

use crate::aim::GroundAim;
use crate::angle::Angle;
use crate::character::{Character, State};
use crate::close_hit::{CloseHit, Damage};
use crate::fixed::Fixed;
use crate::land::Land;
use crate::picture::{Cut, Slope};
use crate::random::Random;
use crate::vector::Vector;

/// Milliseconds that a tool runs, and what one frame takes of them.
pub const TOOL_TIME: i32 = 5000;
const FRAME_TIME: i32 = 20;

/// The cutter's three aims, a notch apart.
pub const CUTTER_LOWEST_AIM: GroundAim = GroundAim::from_units(24576);
pub const CUTTER_HIGHEST_AIM: GroundAim = GroundAim::from_units(40960);
pub const CUTTER_NOTCH: i32 = 8192;

/// The cutter goes forward in stretches of 9 pixels, and gets this far through one in a frame.
const PROGRESS_PER_FRAME: i32 = 3932;
const STRETCH: i32 = 9;
/// How far it looks below the new spot for the floor, and where it then puts the character.
const DROP_TO_GIVE_UP: i32 = 6;
const SETTLING: [(i32, i32); 3] = [(5, 3), (4, 2), (3, 1)];
/// Beyond these the slope of the cut counts as up or down.
const STEEP: Fixed = Fixed::from_units(6553);

/// The pushes of the tools, in tenths of a pixel a frame along a direction.
const PUSH: i32 = 30;
const PUSH_PARTS: i32 = 10;
/// The cutter pushes 15 degrees from straight up, forward; the borer 60, to a side by chance.
const CUTTER_PUSH_ANGLE: Angle = Angle::from_units(2730);
const BORER_PUSH_ANGLE: Angle = Angle::from_units(10922);
const DAMAGE: Damage = Damage::Points(15);

/// The borer bites in 5 of 16 frames, by chance.
const BITES_IN: u32 = 5;
const OUT_OF: u32 = 16;

/// What a character with a digging tool keeps track of.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Digging {
    /// Milliseconds left.
    pub time: i32,
    /// How far the cutter has got, in 65536ths of a stretch.
    pub progress: i32,
    /// Where the cutter's current stretch began.
    pub base: Fixed,
    /// The stretches begun so far.
    pub count: i32,
}

/// One frame of the cutter, up to the point where the world has to see to the land and the others.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CutterStep {
    pub hit: CloseHit,
    pub cut: Cut,
    /// Where it goes if it fits.
    pub spot: Vector,
}

/// One bite of the borer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bite {
    pub hit: CloseHit,
    pub place: Vector,
}

/// The cutter starts on a whole pixel.
pub fn start_cutter(character: &mut Character) {
    character.position.x = character.position.x.first_in_pixel();
    let base = character.position.x;
    character.digging = Digging { time: TOOL_TIME, progress: 0, base, count: 0 };
    character.enter(State::Cutting);
}

/// A borer that stands still starts to fall, if only a little, so that it sinks where it bites.
pub fn start_borer(character: &mut Character) {
    if !character.is_moving() {
        character.velocity.y = Fixed::from_units(1);
    }
    character.digging = Digging { time: TOOL_TIME, ..Digging::default() };
    character.enter(State::Boring);
}

/// The cutter's slope: how much of every step goes down, from its aim.
pub fn slope(aim: GroundAim) -> Fixed {
    let angle = ((2 * aim.units() - 65536) / 3 + 16384).div_euclid(256) * 256;
    Angle::from_units(angle).cos()
}

/// How far the cutter goes down in a frame.
pub fn drop_per_frame(slope: Fixed) -> Fixed {
    let stretch = slope.scaled_by(Fixed::from_pixels(STRETCH));
    stretch.scaled_by(Fixed::from_units(PROGRESS_PER_FRAME)).fraction_of(4, 5)
}

fn slope_of_cut(slope: Fixed) -> Slope {
    if slope < -STEEP {
        Slope::Up
    } else if slope > STEEP {
        Slope::Down
    } else {
        Slope::Level
    }
}

/// Where the cutter gets to in this frame, and what it hits and cuts there.
pub fn cutter_step(character: &mut Character) -> CutterStep {
    let Character { position, facing, .. } = *character;
    let dig = &mut character.digging;
    dig.progress += PROGRESS_PER_FRAME;
    let count = dig.progress / 65536;
    if count != dig.count {
        (dig.base, dig.count) = (position.x, count);
    }
    let slope = slope(character.aim);
    let along = Fixed::from_units(dig.progress % 65536 * STRETCH);
    let spot = Vector::new(facing.toward(along) + dig.base, position.y + drop_per_frame(slope));
    let push = Vector::new(
        facing.toward(CUTTER_PUSH_ANGLE.sin().fraction_of(PUSH, PUSH_PARTS)),
        -CUTTER_PUSH_ANGLE.cos().fraction_of(PUSH, PUSH_PARTS),
    );
    let ahead = Vector::new(facing.toward(Fixed::from_pixels(12)), Fixed::ZERO);
    let hit = CloseHit::new(spot + ahead, 12, 25, DAMAGE, push);
    CutterStep { hit, cut: Cut::Cutter { facing, slope: slope_of_cut(slope) }, spot }
}

/// After the cut, the character goes along if it fits, and settles on what is below. Its time runs out
/// in the end.
pub fn follow_cut(character: &mut Character, spot: Vector, land: &Land) {
    let fits = |place: Vector| !land.blocks(place);
    let start = character.position;
    if !fits(spot) {
        return stop_cutter(character, land);
    }
    if fits(spot.offset_pixels(0, DROP_TO_GIVE_UP)) {
        character.position = start;
        return stop_cutter(character, land);
    }
    character.position = spot;
    let settled = SETTLING.into_iter().find(|&(test, _)| fits(spot.offset_pixels(0, test)));
    if let Some((test, settle)) = settled {
        let lower = spot.offset_pixels(0, settle);
        character.position = if fits(lower) { lower } else { spot.offset_pixels(0, test) };
    }
    character.digging.time -= FRAME_TIME;
    if character.digging.time <= 0 {
        stop_cutter(character, land);
    }
}

/// It comes down onto whatever is below, if that is far enough, and the use is over.
fn stop_cutter(character: &mut Character, land: &Land) {
    let fits = |place: Vector| !land.blocks(place);
    if fits(character.position.offset_pixels(0, DROP_TO_GIVE_UP)) {
        while fits(character.position.offset_pixels(0, 1)) {
            character.position = character.position.offset_pixels(0, 1);
        }
    }
    end_use(character);
}

fn end_use(character: &mut Character) {
    character.stand();
    character.finish_weapon_use();
}

/// One frame of the borer. In its first frame it always bites.
pub fn bore(character: &mut Character, random: &mut Random, frame: i32) -> Option<Bite> {
    let is_first = character.digging.time == TOOL_TIME;
    character.digging.time -= FRAME_TIME;
    let chance = random.draw(frame) / 65536 % OUT_OF;
    let bite = (is_first || chance < BITES_IN).then(|| bite(character, random, frame));
    if character.digging.time <= 0 {
        end_use(character);
    }
    bite
}

fn bite(character: &Character, random: &mut Random, frame: i32) -> Bite {
    let Vector { x, y } = character.position;
    let across = ((random.draw(frame) % 65536) as i32 - 32768) * 3;
    let back = character.facing.toward(Fixed::from_pixels(2));
    let down = (random.draw(frame) % 65536) as i32;
    let place = Vector::new(x + Fixed::from_units(across) - back, y + Fixed::from_units(down));
    let sign = if (random.draw(frame) / 256) % 2 == 1 { -1 } else { 1 };
    let push = Vector::new(
        BORER_PUSH_ANGLE.sin().fraction_of(PUSH, PUSH_PARTS).times(sign),
        -BORER_PUSH_ANGLE.cos().fraction_of(PUSH, PUSH_PARTS),
    );
    Bite { hit: CloseHit::new(place, 16, 16, DAMAGE, push), place }
}

#[cfg(test)]
mod tests;
