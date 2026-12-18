//! The columns of shot runs that belong to no character: the projectile and its blast, and the shots that
//! nothing flies for.

use crate::columns::Row;
use loam::arrow::{Arrow, GRAVITY_WHEN_ASTRAY};
use loam::random::Random;
use loam::twin_gun::{Impact, Met};
use loam::weapon_record::LAUNCHER;
use loam::{Fixed, Projectile, Vector, WeaponRecord, World};

const ARROW_WORD: &str = "arrow";

impl Row<'_> {
    /// The projectile at the start of the row's frame, if there is one.
    pub fn projectile(&self) -> Result<Option<Projectile>, String> {
        if !self.has("p_on") || !self.flag("p_on")? || self.has_arrow()? {
            return Ok(None);
        }
        let record = self.projectile_record()?;
        Ok(Some(Projectile {
            record,
            position: Vector::new(self.fixed("p_x")?, self.fixed("p_y")?),
            velocity: Vector::new(self.fixed("p_vx")?, self.fixed("p_vy")?),
            in_water: self.flag("p_in_water")?,
            fuse: self.number("p_fuse")?,
            rest_left: self.number_or("p_rest", record.rest_time)?,
            floor_bounce: Fixed::from_units(self.number_or("p_floor_bounce", 0)?),
            resting: self.number_or("p_resting", 0)? > 0,
            unsettled: self.number_or("p_resting", 0)? < 0,
            // A spent projectile does not live to see the next row.
            spent: false,
            place_in_order: self.projectile_place()?.unwrap_or(0),
            contacts: 0,
            landings_left: record.landings(),
            // No case of a seeker has come yet.
            steering: None,
            walk: None,
            owner: None,
            piece_number: None,
        }))
    }

    /// Whether the row's projectile is an arrow, which is a body of its own kind.
    fn has_arrow(&self) -> Result<bool, String> {
        Ok(self.has("p_kind") && self.text("p_kind")? == ARROW_WORD && self.flag("p_on")?)
    }

    /// The arrow at the start of the row's frame, if there is one. `shooter` is the character that the
    /// case has shot it: no column names it.
    pub fn arrow(&self, shooter: usize) -> Result<Option<Arrow>, String> {
        if !self.has_arrow()? {
            return Ok(None);
        }
        Ok(Some(Arrow {
            shooter,
            position: Vector::new(self.fixed("p_x")?, self.fixed("p_y")?),
            velocity: Vector::new(self.fixed("p_vx")?, self.fixed("p_vy")?),
            in_water: self.flag("p_in_water")?,
            is_astray: self.number_or("p_gravity", 0)? != 0,
            // A spent arrow does not live to see the next row.
            touched: None,
            place_in_order: 0,
        }))
    }

    /// The weapon that it comes from. The first cases knew only one, and do not tell.
    fn projectile_record(&self) -> Result<&'static WeaponRecord, String> {
        if !self.has("p_kind") {
            return Ok(LAUNCHER);
        }
        let name = self.text("p_kind")?;
        WeaponRecord::named(name).ok_or_else(|| format!("unknown kind of projectile {name:?}"))
    }

    /// Where the world's random numbers stand. Only cases whose bodies draw tell; the value is a whole
    /// 32-bit number, written without a sign.
    pub fn random(&self) -> Result<Option<Random>, String> {
        if !self.has("rng") {
            return Ok(None);
        }
        let text = self.text("rng")?;
        let latest = text.parse().map_err(|_| format!("rng {text:?} is not a 32-bit number"))?;
        Ok(Some(Random::after(latest)))
    }

    /// The projectile's place in the movement order, if there is one and the case tells.
    pub fn projectile_place(&self) -> Result<Option<i32>, String> {
        let tells = self.has("p_list_index") && self.flag("p_on")?;
        tells.then(|| self.number("p_list_index")).transpose()
    }
}

/// The value of a column of what is shot, or `None` if `column` is not one. `flown` is the projectile as it
/// was when its flight of this frame ended, also if it then went off.
pub fn projectile_value(world: &World, flown: Option<&Projectile>, column: &str) -> Option<String> {
    if let Some(value) = arrow_value(world, column) {
        return Some(value);
    }
    let projectile = world.projectiles().find(|projectile| projectile.piece_number.is_none());
    let shown = |value: fn(&Projectile) -> i32| projectile.map_or(0, value);
    // At most one shot leaves in a frame.
    let line_shot = world.line_shots.first();
    let impact = line_shot.copied().flatten();
    let shown_impact = |value: fn(Impact) -> i32| impact.map_or(0, value);
    let number = match column {
        "p_kind" => return Some(projectile.map_or("none", |it| it.record.name).to_string()),
        "p_on" => projectile.is_some().into(),
        "p_x" => shown(|projectile| projectile.position.x.units()),
        "p_y" => shown(|projectile| projectile.position.y.units()),
        "p_vx" => shown(|projectile| projectile.velocity.x.units()),
        "p_vy" => shown(|projectile| projectile.velocity.y.units()),
        "p_in_water" => shown(|projectile| projectile.in_water.into()),
        "p_fuse" => shown(|projectile| projectile.fuse),
        "p_floor_bounce" => shown(|projectile| projectile.floor_bounce.units()),
        "p_resting" => shown(resting_mark),
        "p_list_index" => shown(|projectile| projectile.place_in_order),
        "p_rest" => shown(|projectile| projectile.rest_left),
        "rng" => return Some(world.random.latest().to_string()),
        "p_contacts" => flown.map_or(0, |projectile| projectile.contacts as i32),
        "p_mid_x" => flown.map_or(0, |projectile| projectile.position.x.units()),
        "p_mid_y" => flown.map_or(0, |projectile| projectile.position.y.units()),
        "blast" => (!world.blasts.is_empty()).into(),
        "shot" => line_shot.is_some().into(),
        "shot_met" => shown_impact(|impact| match impact.met {
            Met::Land => 1,
            Met::Character(_) => 2,
        }),
        "shot_x" => shown_impact(|impact| impact.place.x.units()),
        "shot_y" => shown_impact(|impact| impact.place.y.units()),
        _ => return None,
    };
    Some(number.to_string())
}

/// The resting mark as the game keeps it: -1 for a body that has not come to rest since it was made.
pub fn resting_mark(projectile: &Projectile) -> i32 {
    if projectile.unsettled {
        -1
    } else {
        projectile.resting.into()
    }
}

/// The value of a column of the arrow, or `None` if the column is not one of its own and no arrow is there
/// to show. An arrow has no fuse and no middle of its flight to show.
fn arrow_value(world: &World, column: &str) -> Option<String> {
    let number = match column {
        "hit_body" => world.struck.first().map_or(0, |&number| number as i32 + 1),
        "p_gravity" | "p_spent" => match world.bodies.arrows().next() {
            Some(arrow) if column == "p_gravity" && arrow.is_astray => {
                world.rules.gravity.times(GRAVITY_WHEN_ASTRAY).units()
            }
            Some(arrow) if column == "p_spent" => arrow.touched.is_some().into(),
            _ => 0,
        },
        _ => {
            let arrow = world.bodies.arrows().next()?;
            match column {
                "p_kind" => return Some(ARROW_WORD.to_string()),
                "p_on" => 1,
                "p_x" => arrow.position.x.units(),
                "p_y" => arrow.position.y.units(),
                "p_vx" => arrow.velocity.x.units(),
                "p_vy" => arrow.velocity.y.units(),
                "p_in_water" => arrow.in_water.into(),
                "p_fuse" | "p_mid_x" | "p_mid_y" => 0,
                _ => return None,
            }
        }
    };
    Some(number.to_string())
}

#[cfg(test)]
mod tests;
