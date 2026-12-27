//! Training the inborn network by gradient instead of by evolution: proximal policy optimisation,
//! with memory trained through time. It finds the same genes that evolution looks for, so the two
//! can be compared, or combined.

pub mod adam;
pub mod critic;
pub mod even;
pub mod gradient;
pub mod island;
pub mod lesson;
pub mod patience;
pub mod ppo;
pub mod school;
pub mod truth;
pub mod usual;
