//! The states a character can be in, and what they have in common.
//!
//! Rules: specs/03-standing-walking-jumping.md, "States"; the groups in 08.

/// What a character is doing. Everything else it may do depends on this.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    /// Still on the ground, ready.
    Standing,
    /// Standing while it waits for its next turn. Leaving it for [`State::Standing`]
    /// keeps the memory of the last fall.
    Waiting,
    /// Standing with a weapon raised.
    Aiming,
    Walking,
    /// The one frame after a walk step found no ground: about to fall.
    StopPause,
    /// The wind-up before a jump.
    Crouch,
    Jumping,
    /// The recovery after a jump or fall.
    Landing,
    /// In the air without control.
    Falling,
    /// Slow tumbling flight after a hard contact.
    Sliding,
    /// Tumbling flight at high speed.
    Tumbling,
    /// Getting back up after a slide or a steep hard landing.
    GettingUp,
    /// Standing still while a rope shot flies.
    RopeShot,
    /// Hanging on the rope.
    Rope,
    /// Let go of the rope.
    RopeFall,
    /// Holding the fire key: the shot gets stronger.
    Charging,
    /// Between the end of charging and the shot.
    Firing,
    /// The shot has left.
    AfterShot,
    /// The frame after that, before the character is free again.
    ShotDone,
    /// Rising with the uppercut, and falling back after it.
    Uppercut,
    /// Raising the chop and bringing it down, from the frame after the press to the end of the use.
    Chopping,
    /// Carving its way forward with the cutter.
    Cutting,
    /// Sinking into the land with the borer.
    Boring,
    /// On the way to a place that the player has put down.
    JumpingTo,
    /// In the air with a running thruster.
    Thrusting,
    /// In the air with an open glider.
    Gliding,
    /// Hanging on the spring rope.
    SpringRope,
    /// Thrown by a blast.
    Blown,
    /// Thrown back by the water after skipping off it. In all else this is like [`State::Blown`].
    Skimmed,
    /// Out of health, and about to go off. Nothing moves it any more.
    Dying,
    /// Lost to the water.
    Drowning,
    /// Anything the simulation does not know.
    Other,
}

impl State {
    const NAMES: [(State, &'static str); 32] = [
        (State::Standing, "standing"),
        (State::Waiting, "waiting"),
        (State::Aiming, "aiming"),
        (State::Walking, "walking"),
        (State::StopPause, "stop_pause"),
        (State::Crouch, "crouch"),
        (State::Jumping, "jumping"),
        (State::Landing, "landing"),
        (State::Falling, "falling"),
        (State::Sliding, "sliding"),
        (State::Tumbling, "tumbling"),
        (State::GettingUp, "getting_up"),
        (State::RopeShot, "rope_shot"),
        (State::Rope, "rope"),
        (State::RopeFall, "rope_fall"),
        (State::Charging, "charging"),
        (State::Firing, "firing"),
        (State::AfterShot, "after_shot"),
        (State::ShotDone, "shot_done"),
        (State::Uppercut, "uppercut"),
        (State::Chopping, "chopping"),
        (State::Cutting, "cutter"),
        (State::Boring, "borer"),
        (State::JumpingTo, "jumping_to"),
        (State::Thrusting, "thruster"),
        (State::Gliding, "glider"),
        (State::SpringRope, "spring_rope"),
        (State::Blown, "blown"),
        (State::Skimmed, "skimmed"),
        (State::Dying, "dying"),
        (State::Drowning, "drowning"),
        (State::Other, "other"),
    ];

    /// The name used in the specs, in cases and in recordings.
    pub fn name(self) -> &'static str {
        let found = State::NAMES.iter().find(|(state, _)| *state == self);
        found.map_or("other", |(_, name)| name)
    }

    pub fn named(name: &str) -> Option<State> {
        State::NAMES.iter().find(|(_, known)| *known == name).map(|(state, _)| *state)
    }

    /// Standing around, free to start something new.
    pub fn is_idle(self) -> bool {
        use State::*;
        matches!(self, Standing | Waiting | Aiming | Walking | StopPause)
    }

    pub fn group(self) -> Group {
        use State::*;
        match self {
            Standing | Waiting | Aiming | Walking | StopPause | Crouch | Landing => Group::Solid,
            Falling | Sliding | Tumbling | Blown | Skimmed => Group::Flying,
            GettingUp | Dying | Drowning => Group::Flying,
            // A chop changes its place in the order no more than the firing before it (4h, h023).
            RopeShot | Charging | Firing | AfterShot | ShotDone | JumpingTo | Chopping => {
                Group::Flying
            }
            Jumping => Group::Jumping,
            Rope | RopeFall => Group::Roping,
            // The specs say that these may have one of their own.
            Thrusting | Gliding | SpringRope | Uppercut | Cutting | Boring | Other => Group::Other,
        }
    }

    /// A shot is getting ready, and has not left yet.
    pub fn is_preparing_shot(self) -> bool {
        matches!(self, State::Charging | State::Firing)
    }

    /// Using a weapon on the ground. The rope is none.
    pub fn is_using_weapon(self) -> bool {
        self.is_shooting() && self != State::RopeShot
    }

    /// Standing still for a shot, from the key that begins it until it is over.
    pub(crate) fn is_shooting(self) -> bool {
        use State::*;
        matches!(
            self,
            RopeShot
                | Charging
                | Firing
                | AfterShot
                | ShotDone
                | JumpingTo
                | Chopping
                | Uppercut
                | Cutting
                | Boring
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    /// On its feet. Only these can be run into; others pass through everybody else.
    Solid,
    /// Out of control, or busy with a shot.
    Flying,
    Jumping,
    Roping,
    Other,
}
