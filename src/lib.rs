//! The Loam simulation: characters moving and shooting over land, one frame at a time.
//!
//! Nothing in here reads files, draws, or looks at a clock. A [`World`] and the [`Orders`] of one
//! frame go in, the next [`World`] comes out, and the same input always gives the same output down
//! to the last fixed-point unit. Replays and network games depend on that, so there are no
//! floating-point numbers anywhere in this library.
//!
//! Constants say in words, or as a fraction, what they mean. Where one gives no reason, it is simply
//! the rule: the first lines of each file name the spec that has it. Tests use the plain units of
//! the specs' worked examples, 65536 to a pixel.
//!
//! Where to look for what:
//! - [`fixed`], [`vector`], [`angle`]: the arithmetic.
//! - [`land`], [`outline`]: the ground, and the shapes that meet it.
//! - [`rules`]: the numbers a game can be set up with.
//! - [`character`]: what a character is, its states and what entering them does.
//! - [`flight`], [`sweep`], [`obstacles`], [`contact`], [`water`]: the first part of a frame, where
//!   bodies move, hit land and each other, and fall into the water.
//! - [`controls`], [`behaviour`], [`walking`], [`jumping`]: the rest of a frame, where the
//!   character obeys the player and changes state.
//! - [`aim`], [`launcher`], [`projectile`], [`blast`]: aiming, a shot from the key to the hole it makes.
//! - [`weapon_record`]: the values that tell one thrown weapon from another.
//! - [`pieces`]: what some thrown bodies throw out when they go off.
//! - [`random`]: the random numbers of a game, which are the same whenever it is played again.
//! - [`twin_gun`]: a line that is at its end at once, and what it does there.
//! - [`arrow`]: what flies straight and stays where it hits.
//! - [`close_hit`]: the swing, the uppercut and the chop, which reach only what is beside the character.
//! - [`strike`], [`flame`]: drops from a plane, and the flames that some blasts leave.
//! - [`seeker`]: shots that are steered toward a target point.
//! - [`walker`]: dropped bodies that walk along the floor, and one that flies.
//! - [`digger`]: the cutter and the borer, which dig through the land.
//! - [`boxes`] and [`cloud`]: boxes to pick up, and clouds that make sick.
//! - [`picture`]: shapes that whoever runs the game gives: beams, and what tools cut out of the land.
//! - [`tools`]: jumping to another place, and laying a beam.
//! - [`thruster`], [`glider`]: flying with a tool. The spring rope is with the [`rope`].
//! - [`other_weapon`]: how all other weapons are aimed and used, as far as a case describes them.
//! - [`grave`]: what is left of a character that has died.
//! - [`trap`], [`keg`]: what is laid on the land, or lies there from the beginning, and goes off later.
//! - [`rope`]: the rope in all parts of a frame: aiming, the shot, swinging, its keys.
//! - [`world`], [`bodies`]: the order in which all of that happens, and to whom.
//! - [`game`]: whose turn it is and how turns run, around a [`World`] that knows nothing of them.
//! - `unrecorded`: what the specs of the turn leave open, and what the code does until it is known.
//! - [`maps`], [`session`]: test maps, and one player at practice on them, with recordings.

pub mod aim;
pub mod angle;
pub mod arrow;
pub mod behaviour;
pub mod blast;
pub mod bodies;
pub mod boxes;
pub mod character;
pub mod close_hit;
pub mod cloud;
pub mod contact;
pub mod controls;
pub mod digger;
pub mod fixed;
pub mod flame;
pub mod flight;
pub mod game;
pub mod glider;
pub mod grave;
pub mod jumping;
pub mod keg;
pub mod land;
pub mod launcher;
pub mod looks;
pub mod maps;
pub mod obstacles;
pub mod other_weapon;
pub mod outline;
pub mod picture;
pub mod pieces;
pub mod projectile;
pub mod random;
pub mod rope;
pub mod rules;
pub mod seeker;
pub mod session;
pub mod strike;
pub mod sweep;
pub mod thruster;
pub mod tools;
pub mod trap;
pub mod twin_gun;
mod unrecorded;
pub mod vector;
pub mod walker;
pub mod walking;
pub mod water;
pub mod weapon_record;
pub mod world;

pub use angle::Angle;
pub use blast::Blast;
pub use bodies::{Bodies, Body};
pub use character::{Character, Clock, ClockKind, Facing, JumpKind, State};
pub use controls::{Controls, Orders, Selection, Situation, TurnStart, Weapon};
pub use fixed::Fixed;
pub use game::{Game, Interlude, Phase, Sequel, TeamInput, TurnRules};
pub use grave::Grave;
pub use land::{Land, Roof};
pub use other_weapon::OtherWeapon;
pub use projectile::Projectile;
pub use rope::RopeGear;
pub use rules::{RopeRules, Rules, TurnEndHold};
pub use vector::Vector;
pub use weapon_record::{ThrowSettings, WeaponRecord};
pub use world::World;
