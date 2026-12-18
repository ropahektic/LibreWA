//! What the columns of a case row mean: turning rows into characters and orders, and back.

use crate::case::parse_number;
use crate::rope_columns::rope_value;
use loam::aim::GroundAim;
use loam::character::FULL_HEALTH;
use loam::digger::Digging;
use loam::looks::{standing_look, Look, Looks};
use loam::other_weapon::AimPauses;
use loam::session::arsenal;
use loam::thruster::Thruster;
use loam::twin_gun::{firing_part, FiringPart};
use loam::walking::Walk;
use loam::{
    Angle, Character, Clock, ClockKind, Controls, Facing, Fixed, JumpKind, Orders, OtherWeapon,
    Selection, Situation, State, ThrowSettings, TurnStart, Vector, Weapon, WeaponRecord,
};

const CLOCK_WORDS: [(ClockKind, &str); 9] = [
    (ClockKind::Crouch, "crouch"),
    (ClockKind::LandShort, "land_short"),
    (ClockKind::LandLong, "land_long"),
    (ClockKind::LandGentle, "land_gentle"),
    (ClockKind::GetUp, "getup"),
    (ClockKind::GetUpLong, "getup_long"),
    (ClockKind::GetUpHard, "getup_hard"),
    (ClockKind::JumpAfterFire, "jump_after_fire"),
    (ClockKind::LandAfterFire, "land_after_fire"),
];

/// The two parts of firing the twin gun count whole frames down, unlike the clocks above.
const FIRING_WORDS: [(FiringPart, &str); 2] =
    [(FiringPart::Wait, "gun_wait"), (FiringPart::Fire, "gun_fire")];

/// Thrown weapons have their names in their records.
const WEAPON_WORDS: [(Weapon, &str); 12] = [
    (Weapon::None, "none"),
    (Weapon::Rope, "rope"),
    (Weapon::JumpWeapon, "jump_weapon"),
    (Weapon::TwinGun, "twin_gun"),
    (Weapon::Thruster, "thruster"),
    (Weapon::Glider, "glider"),
    (Weapon::SpringRope, "spring_rope"),
    (Weapon::Swing, "swing"),
    (Weapon::Chop, "chop"),
    (Weapon::Uppercut, "uppercut"),
    (Weapon::Trap, "trap"),
    (Weapon::PickCharacter, "pick"),
];

/// The columns of a character that a case gives, by their plain names: its input, and what the turn
/// around it has decided. The simulation goes by them and does not predict them.
const GIVEN: [&str; 40] = [
    "spring_rest",
    "list_index",
    "weapon",
    "weapon_raised",
    "weapon_in_use",
    "weapons_on",
    "other_kind",
    "input_lock",
    "has_turn",
    "paused",
    "in_left",
    "in_right",
    "in_up",
    "in_down",
    "in_face_left",
    "in_face_right",
    "in_no_turn",
    "in_jump",
    "in_backjump",
    "in_fire",
    "in_fire_up",
    "in_select",
    "in_select_late",
    "in_pause",
    "in_turn_end",
    "in_die",
    "in_heal",
    "in_idle_restart",
    "fuse_setting",
    "bounce_high",
    "in_target_x",
    "in_target_y",
    "beam_shape",
    // Where the target point really is: how the game finds a free place for it is open (10, Block T).
    "target_x",
    "target_y",
    // These belong to nobody. Only a case with whole turns in it has what the two clocks go by.
    "wind",
    "gravity_now",
    "turn_clock",
    "retreat_clock",
    // The arrow's turned outline: the outlines and the arithmetic of the turn are open (10, Block A).
    "p_turn",
];

/// Whether a case gives this column, called by its plain name. Only runs with the columns of a rope have
/// its shots predicted.
pub fn is_given(column: &str, rope_run: bool) -> bool {
    GIVEN.contains(&column) || (column == "shot_flying" && !rope_run)
}

/// One row of a case, with its values reachable by column name.
#[derive(Clone, Copy)]
pub struct Row<'a> {
    pub columns: &'a [String],
    pub values: &'a [String],
    /// What the names of the wanted character's columns begin with.
    pub prefix: &'a str,
}

impl<'a> Row<'a> {
    fn index(&self, column: &str) -> Option<usize> {
        self.columns.iter().position(|name| name.strip_prefix(self.prefix) == Some(column))
    }

    pub fn has(&self, column: &str) -> bool {
        self.index(column).is_some()
    }

    pub fn text(&self, column: &str) -> Result<&'a str, String> {
        let index = self.index(column);
        index
            .map(|index| self.values[index].as_str())
            .ok_or_else(|| format!("no column \"{}{column}\"", self.prefix))
    }

    pub fn number(&self, column: &str) -> Result<i32, String> {
        parse_number(self.text(column)?)
    }

    pub fn fixed(&self, column: &str) -> Result<Fixed, String> {
        self.number(column).map(Fixed::from_units)
    }

    pub fn flag(&self, column: &str) -> Result<bool, String> {
        self.number(column).map(|value| value > 0)
    }

    pub fn place_in_order(&self) -> Result<i32, String> {
        self.number("list_index")
    }

    pub fn weapon_in_use(&self) -> Result<bool, String> {
        self.flag("weapon_in_use")
    }

    /// What the player has set for thrown weapons. Where a case does not tell, nothing depends on it.
    pub fn throw_settings(&self) -> Result<ThrowSettings, String> {
        Ok(ThrowSettings {
            fuse_seconds: self.number_or("fuse_setting", 0)? + 1,
            bounces_high: self.number_or("bounce_high", 0)? > 0,
        })
    }

    /// Whether the character is still in the world. If it is not, its other columns say nothing.
    pub fn is_present(&self) -> Result<bool, String> {
        Ok(self.number_or("present", 1)? > 0)
    }

    /// The character as it is at the start of the row's frame. No column tells how water slows it
    /// down: that is the same for the whole run.
    pub fn character(&self, water_damping: Fixed) -> Result<Character, String> {
        if !self.is_present()? {
            return Ok(Character::standing_at(Vector::ZERO, Facing::Right));
        }
        let frames_to_shot = self.frames_to_shot()?;
        Ok(Character {
            // Not in the row: the top of the case tells it.
            team: 0,
            position: Vector::new(self.fixed("x")?, self.fixed("y")?),
            velocity: Vector::new(self.fixed("vx")?, self.fixed("vy")?),
            state: State::named(self.text("state")?)
                .ok_or_else(|| format!("unknown state {:?}", self.text("state")))?,
            facing: if self.number("facing")? < 0 { Facing::Left } else { Facing::Right },
            turned_by_contact_at: self.number("facing_set_frame")?,
            rotation: Angle::from_units(self.number("angle")?),
            in_water: self.flag("in_water")?,
            water_damping,
            gravity_applied: self.flag("gravity_applied")?,
            resting: self.flag("rest_counter")?,
            place_in_order: self.place_in_order()?,
            changed_group: false,
            hardest_contact: Vector::new(
                self.fixed("max_contact_vx")?,
                self.fixed("max_contact_vy")?,
            ),
            hard_landing: self.flag("hard_landing")?,
            fall_hurt: self.number("fall_hurt_gate")?,
            idle_frames: self.number("idle_count")?,
            walk: self.walk()?,
            jump_kind: match self.number("jump_kind")? {
                0 => JumpKind::Hop,
                kind if kind > 0 => JumpKind::Forward,
                _ => JumpKind::Back,
            },
            double_back_jump: self.flag("double_back_jump")?,
            clock: self.clock()?,
            health: self.number_or("health", FULL_HEALTH)?,
            fresh_losses: Vec::new(),
            aim: GroundAim::from_units(self.number_or("aim", GroundAim::LEVEL.units())?),
            aim_pauses: AimPauses::default(),
            power: Fixed::from_units(self.number_or("power", 0)?),
            throw_settings: self.throw_settings()?,
            shot_weapon: if frames_to_shot.is_some() { Weapon::TwinGun } else { Weapon::LAUNCHER },
            wait_before_shot: frames_to_shot.unwrap_or(0),
            shots_left: self.number_or("gun_shots_left", 0)?,
            wait_after_shot: 0,
            target: self.target()?,
            beam_picture: 0,
            strike_direction: Facing::Right,
            herd_size: 1,
            jump_progress: Fixed::from_units(self.number_or("jump_progress", 0)?),
            thruster: Thruster {
                fuel: Fixed::from_units(self.number_or("thrust_fuel", 0)?),
                side: Fixed::from_units(self.number_or("thrust_side", 0)?),
                up: Fixed::from_units(self.number_or("thrust_up", 0)?),
            },
            digging: self.digging()?,
            frames_dying: 0,
            sick_dose: self.number_or("sick_dose", 0)?,
            weapon_in_use: self.weapon_in_use()?,
            rope: self.rope_gear()?,
            looks: self.looks()?,
        })
    }

    /// What the character shows and waits for, in the cases that follow every random number.
    pub fn looks(&self) -> Result<Option<Looks>, String> {
        if !self.has("look") {
            return Ok(None);
        }
        let look = |column| {
            let word = self.text(column)?;
            Look::named(word).ok_or_else(|| format!("unknown look {word:?}"))
        };
        let health = self.number_or("health", FULL_HEALTH)?;
        let standing = standing_look(health, self.number_or("sick_dose", 0)?);
        let (current, next) = (look("look")?, look("look_next")?);
        // Only the first of the looks to come is told. After an idle look the standing one follows.
        let queue = match next {
            Look::Other => Vec::new(),
            Look::Standing | Look::StandingWeak | Look::StandingSick => vec![next],
            _ => vec![next, standing],
        };
        Ok(Some(Looks {
            look: current,
            phase: self.number("look_phase")?,
            queue,
            wait: self.number("look_wait")?,
            hurt: self.number("look_hurt")?,
            sound_wait: self.number_or("sound_wait", 0)?,
        }))
    }

    /// The place that the character's tool goes by, as the game has corrected it. 0 stands for none.
    fn target(&self) -> Result<Option<Vector>, String> {
        let (x, y) = (self.number_or("target_x", 0)?, self.number_or("target_y", 0)?);
        Ok((x != 0 || y != 0).then(|| Vector::new(Fixed::from_units(x), Fixed::from_units(y))))
    }

    /// The point that the player puts down in this row's frame, in whole pixels. How the game moves it to a
    /// free place is open (10, Block T), so where the next row tells the corrected point, that is the one.
    fn put_down_target(&self, next_row: &Row) -> Result<Option<Vector>, String> {
        let (x, y) = (self.number_or("in_target_x", 0)?, self.number_or("in_target_y", 0)?);
        if x == 0 && y == 0 {
            return Ok(None);
        }
        Ok(Some(next_row.target()?.unwrap_or(Vector::ZERO.offset_pixels(x, y))))
    }

    /// What a digging tool has done so far. These columns are carried over from the case.
    fn digging(&self) -> Result<Digging, String> {
        Ok(Digging {
            time: self.number_or("tool_time", 0)?,
            progress: self.number_or("cut_progress", 0)?,
            base: Fixed::from_units(self.number_or("cut_base", 0)?),
            count: self.number_or("cut_count", 0)?,
        })
    }

    fn walk(&self) -> Result<Walk, String> {
        Ok(Walk {
            phase: self.fixed("walk_phase")?,
            anchor: self.fixed("walk_anchor_x")?,
            anchored_stride: self.number("walk_cycle")?,
            direction: match self.number("walk_dir_last")? {
                0 => None,
                direction if direction < 0 => Some(Facing::Left),
                _ => Some(Facing::Right),
            },
            distance: Fixed::from_units(self.number_or("walk_distance", 0)?),
            started_at: self.number_or("walk_start_frame", 0)?,
        })
    }

    /// The two columns above came later. Only games where walks need a pause depend on them.
    pub fn knows_last_walk(&self) -> bool {
        self.has("walk_distance") && self.has("walk_start_frame")
    }

    /// The value of a column that not all groups of cases have.
    pub fn number_or(&self, column: &str, default: i32) -> Result<i32, String> {
        if self.has(column) {
            self.number(column)
        } else {
            Ok(default)
        }
    }

    /// The words `walk` and `other` stand for no clock: a walk shows its own phase instead.
    fn clock(&self) -> Result<Option<Clock>, String> {
        let elapsed = self.fixed("clock")?;
        Ok(find_by_word(&CLOCK_WORDS, self.text("clock_kind")?).map(|kind| Clock { kind, elapsed }))
    }

    /// How long it still is until the shot of somebody who is firing the twin gun.
    pub fn frames_to_shot(&self) -> Result<Option<i32>, String> {
        let part = find_by_word(&FIRING_WORDS, self.text("clock_kind")?);
        part.map(|part| Ok(part.wait_before_shot(self.number("clock")?))).transpose()
    }

    /// The weapon in hand. `others` are those that the case describes.
    fn weapon(&self, others: &[OtherWeapon]) -> Result<Weapon, String> {
        let other = self.other_weapon(others)?.map_or(Weapon::Other, |&it| Weapon::Described(it));
        Ok(weapon_named(self.text("weapon")?).unwrap_or(other))
    }

    /// The row that tells what the fire key of this row uses, and whether it may. A weapon that is used
    /// in a jump is gone by the row of the key itself, so only the row before still knows.
    fn armed_row<'b>(
        &'b self,
        row_before: Option<&'b Row<'b>>,
        others: &[OtherWeapon],
    ) -> Result<&'b Row<'b>, String> {
        let Some(before) = row_before else {
            return Ok(self);
        };
        let just_used = self.weapon(others)? == Weapon::None
            && before.weapon(others)? == Weapon::JumpWeapon
            && self.flag("in_fire")?;
        Ok(if just_used { before } else { self })
    }

    /// Which of the case's other weapons the character has in hand. Older cases do not tell.
    pub fn other_weapon<'b>(
        &self,
        weapons: &'b [OtherWeapon],
    ) -> Result<Option<&'b OtherWeapon>, String> {
        let number = self.number_or("other_kind", -1)?;
        if number == -1 || !self.is_present()? {
            return Ok(None);
        }
        let weapon = usize::try_from(number).ok().and_then(|number| weapons.get(number));
        weapon.map(Some).ok_or_else(|| format!("the case does not describe other weapon {number}"))
    }

    /// The weapon that this row's frame puts in the character's hand, which the next row names. Older
    /// cases have no such column, and no selects.
    ///
    /// What the turn logic selects after the step, in `in_select_late`, is the late weapon. The next row
    /// names only one weapon. So of two selects in one frame the first would stay unknown, and such a case
    /// is refused.
    fn selection(
        &self,
        turn_starts: Option<TurnStart>,
        next_row: &Row,
        others: &[OtherWeapon],
    ) -> Result<Option<Selection>, String> {
        let mut selects = self.number_or("in_select", 0)?.max(0);
        if !next_row.flag("has_turn")? {
            // Without the turn no select does anything. With it, the end of the turn has already put
            // away again what was selected.
            return if selects > 0 && self.flag("has_turn")? {
                Err("a character selects a weapon in the last frame of its turn, and no row tells \
                    which"
                    .into())
            } else {
                Ok(None)
            };
        }
        if self.game_selects(turn_starts)? {
            selects -= 1;
        }
        if selects + self.number_or("in_select_late", 0)?.max(0) > 1 {
            return Err("a character selects two weapons in one frame, of which only the last is \
                known"
                .into());
        }
        if selects == 0 || !next_row.is_present()? {
            return Ok(None);
        }
        let weapon = next_row.weapon(others)?;
        // A weapon that the case does not describe may set the aim, and nobody says to what.
        let may_set_aim = matches!(weapon, Weapon::Other | Weapon::JumpWeapon);
        let aim = if may_set_aim && next_row.has("aim") {
            Some(GroundAim::from_units(next_row.number("aim")?))
        } else {
            None
        };
        Ok(Some(Selection { weapon, raised_when_idle: next_row.flag("weapon_raised")?, aim }))
    }

    /// What the game itself puts in the character's hand after the step, if that has the turn by then.
    fn late_weapon(&self, next_row: &Row, others: &[OtherWeapon]) -> Result<Weapon, String> {
        if self.number_or("in_select_late", 0)? > 0 && next_row.flag("has_turn")? {
            next_row.weapon(others)
        } else {
            Ok(Weapon::None)
        }
    }

    /// Whether the first select of the frame is the game's own, which gives the character its weapon at the
    /// start of the turn. Nobody raises a weapon for that.
    fn game_selects(&self, turn_starts: Option<TurnStart>) -> Result<bool, String> {
        Ok(turn_starts == Some(TurnStart::BeforeSteps) && self.number_or("in_select", 0)? > 0)
    }

    /// Whether the turn begins in this frame, and when. The game does it after the steps, with a late
    /// select. In a few runs there is a first select or a key instead, and then the turn is taken to have
    /// begun before them.
    fn turn_start(&self, next_row: &Row, controls: &Controls) -> Result<Option<TurnStart>, String> {
        if self.flag("has_turn")? || !next_row.flag("has_turn")? {
            return Ok(None);
        }
        let selects = self.number_or("in_select", 0)? > 0;
        let selects_late = self.number_or("in_select_late", 0)? > 0;
        let starts_early = !selects_late && (selects || *controls != Controls::NONE);
        Ok(Some(if starts_early { TurnStart::BeforeSteps } else { TurnStart::AfterSteps }))
    }

    /// The keys of the row's frame.
    pub fn controls(&self) -> Result<Controls, String> {
        let count = |column| self.number(column).map(|count| count.max(0) as u32);
        Ok(Controls {
            left: self.flag("in_left")?,
            right: self.flag("in_right")?,
            up: self.flag("in_up")?,
            down: self.flag("in_down")?,
            face_left: self.flag("in_face_left")?,
            face_right: self.flag("in_face_right")?,
            no_turn: self.flag("in_no_turn")?,
            fire: self.flag("in_fire")?,
            fire_release: self.number_or("in_fire_up", 0)? > 0,
            jumps: count("in_jump")?,
            back_jumps: count("in_backjump")?,
            ..Controls::NONE
        })
    }

    /// The row's inputs and the facts the case gives for its frame.
    ///
    /// Runs without rope columns stop before the turn changes, and only tell whether a shot flies.
    pub fn orders(
        &self,
        row_before: Option<&Row>,
        next_row: &Row,
        others: &[OtherWeapon],
    ) -> Result<Orders, String> {
        let rope_run = self.describes_rope();
        let armed_row = self.armed_row(row_before, others)?;
        let controls = Controls { target: self.put_down_target(next_row)?, ..self.controls()? };
        let turn_starts = self.turn_start(next_row, &controls)?;
        let (armed_row, raising_row) =
            if self.game_selects(turn_starts)? { (next_row, next_row) } else { (armed_row, self) };
        Ok(Orders {
            controls,
            situation: Situation {
                has_turn: self.flag("has_turn")?,
                turn_starts,
                turn_paused: self.flag("paused")?,
                turn_ends: rope_run && self.flag("in_turn_end")?,
                starts_dying: self.number_or("in_die", 0)? > 0,
                health_gained: self.number_or("in_heal", 0)?,
                idling_restarts: self.number_or("in_idle_restart", 0)? > 0,
                turn_pauses: rope_run && self.flag("in_pause")?,
                weapon: armed_row.weapon(others)?,
                selection: self.selection(turn_starts, next_row, others)?,
                late_weapon: self.late_weapon(next_row, others)?,
                weapon_raised_when_idle: raising_row.flag("weapon_raised")?,
                recorded_shot: if rope_run { None } else { Some(self.flag("shot_flying")?) },
                weapons_enabled: armed_row.flag("weapons_on")?,
                input_locked: self.flag("input_lock")?,
                has_no_target: false,
            },
        })
    }
}

/// The value of a column that a case supplies, or `None` if `column` is not one: the reverse of
/// [`Row::orders`].
pub fn given_value(character: &Character, orders: &Orders, column: &str) -> Option<String> {
    let Orders { controls, situation } = orders;
    let number = match column {
        "weapon" => return Some(word_for_weapon(situation.weapon).to_string()),
        "list_index" => character.place_in_order,
        "weapon_in_use" => character.weapon_in_use.into(),
        "input_lock" => situation.input_locked.into(),
        "has_turn" => situation.has_turn.into(),
        "paused" => situation.turn_paused.into(),
        "weapon_raised" => situation.weapon_raised_when_idle.into(),
        "weapons_on" => situation.weapons_enabled.into(),
        "in_left" => controls.left.into(),
        "in_right" => controls.right.into(),
        "in_up" => controls.up.into(),
        "in_down" => controls.down.into(),
        "in_face_left" => controls.face_left.into(),
        "in_face_right" => controls.face_right.into(),
        "in_jump" => controls.jumps as i32,
        "in_backjump" => controls.back_jumps as i32,
        "in_fire" => controls.fire.into(),
        "in_fire_up" => controls.fire_release.into(),
        "in_no_turn" => controls.no_turn.into(),
        "in_select" => situation.selection.is_some().into(),
        "in_pause" => situation.turn_pauses.into(),
        "in_turn_end" => situation.turn_ends.into(),
        "in_die" => situation.starts_dying.into(),
        "in_heal" => situation.health_gained,
        "in_idle_restart" => situation.idling_restarts.into(),
        _ => return None,
    };
    Some(number.to_string())
}

/// What the simulation says about one character in one row.
pub struct Prediction<'a> {
    /// The character at the start of the row's frame.
    pub character: &'a Character,
    /// The character half a frame earlier: after its flight, before it obeyed any keys.
    pub after_flight: &'a Character,
    /// The case has the columns of a rope run.
    pub rope_run: bool,
    /// The character is still in the world.
    pub present: bool,
}

impl Prediction<'_> {
    /// The value of a column, or `None` for the columns that a case supplies rather than asks for.
    /// A character that has left the world has nothing but zeros.
    pub fn value(&self, column: &str) -> Option<String> {
        let value = self.value_if_present(column)?;
        Some(if self.present { value } else { "0".to_string() })
    }

    fn value_if_present(&self, column: &str) -> Option<String> {
        let Prediction { character, after_flight, rope_run, present } = self;
        if let Some(value) = looks_value(character, column) {
            return Some(value);
        }
        let number = match column {
            "present" => (*present).into(),
            "sick_dose" => character.sick_dose,
            "state" => return Some(character.state.name().to_string()),
            "mid_state" => return Some(after_flight.state.name().to_string()),
            "clock_kind" => return Some(shown_clock(character).0.to_string()),
            "clock" => shown_clock(character).1,
            "gun_shots_left" => character.shots_left,
            "jump_progress" => character.jump_progress.units(),
            "thrust_fuel" => character.thruster.fuel.units(),
            "thrust_side" => character.thruster.side.units(),
            "thrust_up" => character.thruster.up.units(),
            "spring_v" => character.rope.spring.speed.units(),
            "x" => character.position.x.units(),
            "y" => character.position.y.units(),
            "vx" => character.velocity.x.units(),
            "vy" => character.velocity.y.units(),
            "facing" => character.facing.sign(),
            "facing_set_frame" => character.turned_by_contact_at,
            "angle" => character.rotation.units(),
            "in_water" => character.in_water.into(),
            "gravity_applied" => character.gravity_applied.into(),
            "rest_counter" => character.resting.into(),
            "max_contact_vx" => character.hardest_contact.x.units(),
            "max_contact_vy" => character.hardest_contact.y.units(),
            "hard_landing" => character.hard_landing.into(),
            "fall_hurt_gate" => character.fall_hurt,
            "idle_count" => character.idle_frames,
            "health" => character.health,
            "aim" => character.aim.units(),
            "power" => character.power.units(),
            "walk_phase" => character.walk.phase.units(),
            "walk_anchor_x" => character.walk.anchor.units(),
            "walk_cycle" => character.walk.anchored_stride,
            "walk_distance" => character.walk.distance.units(),
            "walk_start_frame" => character.walk.started_at,
            "walk_dir_last" => character.walk.direction.map_or(0, Facing::sign),
            "jump_kind" => match character.jump_kind {
                JumpKind::Forward => 1,
                JumpKind::Back => -1,
                JumpKind::Hop => 0,
            },
            "double_back_jump" => character.double_back_jump.into(),
            "mid_x" => after_flight.position.x.units(),
            "mid_y" => after_flight.position.y.units(),
            "mid_vx" => after_flight.velocity.x.units(),
            "mid_vy" => after_flight.velocity.y.units(),
            _ if *rope_run => return rope_value(&character.rope, column),
            _ => return None,
        };
        Some(number.to_string())
    }
}

/// The columns of what a character shows, for one whose looks are followed.
/// Somebody who has left the world has none, but still has the columns.
pub fn looks_value(character: &Character, column: &str) -> Option<String> {
    match &character.looks {
        Some(looks) => looks_of(looks, column),
        None => looks_of(&Looks::standing(Look::Other), column),
    }
}

pub fn looks_of(looks: &Looks, column: &str) -> Option<String> {
    let number = match column {
        "look" => return Some(looks.look.name()),
        "look_next" => return Some(looks.queue.first().map_or(Look::Other, |&look| look).name()),
        "look_phase" => looks.phase,
        "look_wait" => looks.wait,
        "look_hurt" => looks.hurt,
        "sound_wait" => looks.sound_wait,
        _ => return None,
    };
    Some(number.to_string())
}

fn shown_clock(character: &Character) -> (&'static str, i32) {
    if let Some((part, frames_left)) = firing_part(character) {
        return (word_for(&FIRING_WORDS, part), frames_left);
    }
    match character.clock {
        Some(clock) => (word_for(&CLOCK_WORDS, clock.kind), clock.elapsed.units()),
        None if character.state == State::Walking => ("walk", character.walk.phase.units()),
        None => ("other", 0),
    }
}

/// The weapon of this name, if it is one that has a name of its own.
pub fn weapon_named(word: &str) -> Option<Weapon> {
    let named = find_by_word(&WEAPON_WORDS, word);
    named.or_else(|| WeaponRecord::named(word).map(Weapon::Thrown)).or_else(|| arsenal::named(word))
}

/// Every weapon that 10 describes is written by its word; the others are `other`.
pub fn word_for_weapon(weapon: Weapon) -> &'static str {
    match weapon {
        Weapon::Thrown(record) => record.name,
        _ => find_by_meaning(&WEAPON_WORDS, weapon)
            .or_else(|| arsenal::name_of(weapon))
            .unwrap_or("other"),
    }
}

fn find_by_meaning<T: PartialEq>(words: &[(T, &'static str)], wanted: T) -> Option<&'static str> {
    words.iter().find(|(meaning, _)| *meaning == wanted).map(|(_, word)| *word)
}

fn find_by_word<T: Copy>(words: &[(T, &str)], wanted: &str) -> Option<T> {
    words.iter().find(|(_, word)| *word == wanted).map(|(meaning, _)| *meaning)
}

fn word_for<T: PartialEq>(words: &[(T, &'static str)], wanted: T) -> &'static str {
    words.iter().find(|(meaning, _)| *meaning == wanted).map_or("other", |(_, word)| word)
}
