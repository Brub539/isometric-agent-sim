//! Training the inborn network by gradient instead of by evolution: proximal policy optimisation,
//! with memory trained through time. It finds the same genes that evolution looks for, so the two
//! can be compared, or combined.

pub mod adam;
pub mod critic;
pub mod delay;
pub mod gradient;
pub mod island;
pub mod lesson;
pub mod ppo;
pub mod school;
pub mod tournament;
pub mod truth;
