//! The columns of shot runs that belong to no character: the projectile and its blast, and the shots that
//! nothing flies for.

use crate::columns::Row;
use loam::random::Random;
use loam::twin_gun::{Impact, Met};
use loam::weapon_record::LAUNCHER;
use loam::{Fixed, Projectile, Vector, WeaponRecord, World};

impl Row<'_> {
    /// The projectile at the start of the row's frame, if there is one.
    pub fn projectile(&self) -> Result<Option<Projectile>, String> {
        if !self.has("p_on") || !self.flag("p_on")? {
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
        "p_resting" => shown(|projectile| projectile.resting.into()),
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

#[cfg(test)]
mod tests;
