//! The conformance runner (ADR-015, spec 006): the pieces shared by the test targets that run the
//! collection and by the unit tests.
#![allow(dead_code)]

pub mod capabilities;
pub mod case;
pub mod checks;
pub mod collection;
pub mod compose;
pub mod db;
pub mod expect;
pub mod expected;
pub mod export;
pub mod fix;
pub mod gramread;
pub mod graph;
pub mod identify;
pub mod load;
pub mod normalize;
pub mod reject;
pub mod results;
pub mod settings;
pub mod suite;
pub mod value;
