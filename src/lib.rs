//! `attestation-core` — the common shape of "who says so".
//!
//! A neutral layer. It belongs to no consumer, privileges none, and imposes nothing.
//!
//! # What this is
//!
//! Several unrelated domains turn out to have one structure: **parties with asymmetric
//! information, and attestations that gate eligibility.** A hemp lot with a certificate of
//! analysis, a health record with a consent, an event with a fire-marshal occupancy permit —
//! each is a claim about a thing, made by somebody, by some method, against some
//! jurisdiction's standard, on some date.
//!
//! Those five facts are this crate. The domains supply the sixth: **what is being attested
//! to.** That is the `C` type parameter — a *criterion*. For a hemp lot it is an analyte;
//! for an event it is a permit class. The machinery does not change.
//!
//! # The load-bearing idea
//!
//! **A measurement made against the wrong question is not evidence about this one.**
//!
//! [`Eligibility::NotDetermined`] exists because a certificate that did not cover what a
//! standard requires proves *nothing* about that standard — not passage, and not failure.
//! Collapsing it to a failure is a false negative; collapsing it to a pass is worse. The
//! honest answer names what is missing.
//!
//! This is checked **before** any value is read, by [`coverage_gap`], because the question
//! "did anyone measure the right thing?" precedes the question "what did it say?"
//!
//! # What this crate does not contain, deliberately
//!
//! - **No price, no score, no rating, no rank.** Aggregating attestations into one number
//!   destroys the provenance the model exists to preserve. A consumer may sort by an
//!   attribute; this layer must not decide what "better" means.
//! - **No `b`, no token, no reward, no cap, no reputation, no proof-of-unique-life.** Those
//!   belong to one project's economics. A shared layer carrying them would make every
//!   consumer subordinate to that project, which is the opposite of neutral.
//! - **No `Verified` variant and no `Certified` boolean** on [`Attestor`]. Those would let a
//!   self-reported number render identically to an independent assessment, which is the
//!   exact collapse this crate exists to prevent.
//!
//! Each of those absences has a test. Removing one deletes an explanation of why it must
//! not exist.
//!
//! # Non-capture
//!
//! This crate is permissively licensed (MIT OR Apache-2.0) and may be forked, vendored or
//! republished by anyone, for any purpose, without permission. **No consumer is privileged.**
//! Its repository location implies no ownership of, or authority over, anything that
//! depends on it. If the organisation hosting it disappeared tomorrow, every consumer could
//! continue — which is the only test of neutrality that means anything.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};

// ── measurement ───────────────────────────────────────────────────────────────

/// Measured, or not. **Exactly two states.** No gap-filling, no imputation, no
/// "estimated from a similar case". If nobody measured it, the type says so and every
/// surface built on it says so.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Measured<T> {
    Value(T),
    NotMeasured,
}

impl<T> Measured<T> {
    pub fn as_value(&self) -> Option<&T> {
        match self {
            Measured::Value(v) => Some(v),
            Measured::NotMeasured => None,
        }
    }
    pub fn is_measured(&self) -> bool {
        matches!(self, Measured::Value(_))
    }
}

/// A quantity in the unit it was recorded in. **Never silently converted** — a conversion
/// is a derived value and belongs to whoever derived it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Value {
    pub amount: f64,
    pub unit: String,
}

impl Value {
    pub fn new(amount: f64, unit: impl Into<String>) -> Self {
        Value {
            amount,
            unit: unit.into(),
        }
    }
}

// ── jurisdiction ──────────────────────────────────────────────────────────────

/// Whose rules apply.
///
/// **`Tribal` is first-class and is never folded into `State`.** A tribal nation is not a
/// subdivision of the state whose borders happen to surround it, and a type that models it
/// as one encodes that error into every downstream record. This matters wherever a
/// standard's authority is jurisdictional — which is everywhere this crate is used.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Jurisdiction {
    Federal,
    State(String),
    /// PR, USVI, GU, AS, MP, DC.
    Territory(String),
    /// First-class. Never a `State`.
    Tribal(String),
    Foreign(String),
}

// ── who says so ───────────────────────────────────────────────────────────────

/// The party making an attestation.
///
/// Names are deliberately domain-neutral. An `IndependentAssessor` is a laboratory in one
/// domain and a fire marshal in another; a `Counterparty` is a buyer in one and a promoter
/// in another. A consumer may alias these to its own vocabulary — what must not happen is
/// the shared layer speaking one domain's language and calling itself neutral.
///
/// **There is no `Verified` variant and no `Certified` boolean.** `SelfReported` is honest
/// and useful — most of agriculture and most of event operations run on it. What must never
/// happen is a self-reported figure rendering identically to an independent one, and the way
/// to guarantee that is to have no variant that flattens the difference.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Attestor {
    /// Honest and useful. Not a lesser kind of truth — a differently-sourced one.
    SelfReported,
    /// A laboratory, surveyor, inspector, fire marshal — someone with no stake in the answer.
    IndependentAssessor { id: String },
    /// A body that certifies against a published scheme: Oregon Tilth, NSF, an AOSCA-member
    /// seed-certifying agency, a licensing authority. Names the **body**, so a reader can
    /// weigh it. It does not assert a verdict.
    Certifier { body: String },
    /// The other side of the transaction — buyer, promoter, purchaser.
    Counterparty,
}

// ── the attestation ───────────────────────────────────────────────────────────

/// What was attested to. Generic over the domain's criterion type `C`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Attribute<C> {
    /// Something an instrument or an inspection can be pointed at.
    Measurable(C),
    /// Irreducibly a judgement — "'A' grade", aesthetic assessment, "adequate egress".
    /// Real terms with real money attached. The type records **whose judgement** rather
    /// than pretending to a number.
    Subjective { judged_by: String },
}

/// The procedure performed, and — the load-bearing part — **what it actually covered.**
///
/// A method's *name* is not enough. "HPLC" or "site inspection" says nothing about which
/// criteria were examined, and it is the coverage that determines whether a standard can
/// be evaluated at all.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Method<C> {
    pub name: String,
    /// Exactly which criteria this procedure examined.
    pub covered: Vec<C>,
}

/// One attestation: a claim about one attribute, by one party, by one method, against one
/// jurisdiction's standard, on one date.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Attestation<C> {
    pub attribute: Attribute<C>,
    pub value: Measured<Value>,
    pub method: Method<C>,
    /// Whose standard the procedure targeted. **A result is not portable across standards** —
    /// a figure obtained against one jurisdiction's definition is not evidence against
    /// another's.
    pub tested_to: Jurisdiction,
    pub attestor: Attestor,
    pub sampled: String,
}

// ── eligibility ───────────────────────────────────────────────────────────────

/// A threshold, and **the criteria required to evaluate it.**
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Standard<C> {
    pub jurisdiction: Jurisdiction,
    pub name: String,
    /// Every criterion that must have been covered for this standard to be evaluable at all.
    pub requires: Vec<C>,
    pub limit: Value,
}

/// The outcome of evaluating attestations against a standard.
///
/// **`NotDetermined` is neither a pass nor a failure.** It is the honest state of a question
/// nobody asked.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Eligibility<C> {
    Meets,
    Exceeds {
        by: Value,
    },
    /// Coverage was insufficient. Names what is missing, so the gap is actionable rather
    /// than merely reported.
    NotDetermined {
        missing: Vec<C>,
    },
}

impl<C> Eligibility<C> {
    /// True only for `Exceeds`. **Deliberately narrow** — `NotDetermined` must never be
    /// read as a failure by a caller reaching for a boolean.
    pub fn is_failure(&self) -> bool {
        matches!(self, Eligibility::Exceeds { .. })
    }
    /// True only for `Meets`.
    pub fn is_pass(&self) -> bool {
        matches!(self, Eligibility::Meets)
    }
}

/// Which of a standard's required criteria were **not** covered by any measured attestation.
///
/// Empty result means the standard is evaluable. Non-empty means it is not, and the contents
/// are exactly what is missing.
///
/// An attestation whose value is `NotMeasured` contributes **no coverage** — a test that was
/// ordered but not run examines nothing, and counting it would be the vacuous pass this
/// whole design exists to prevent.
pub fn coverage_gap<C: PartialEq + Clone>(
    attestations: &[Attestation<C>],
    standard: &Standard<C>,
) -> Vec<C> {
    let mut covered: Vec<&C> = Vec::new();
    for a in attestations {
        if a.value.is_measured() {
            for c in &a.method.covered {
                covered.push(c);
            }
        }
    }
    standard
        .requires
        .iter()
        .filter(|need| !covered.iter().any(|got| *got == *need))
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    enum TestCriterion {
        A,
        B,
    }

    fn att(covered: Vec<TestCriterion>, measured: bool) -> Attestation<TestCriterion> {
        Attestation {
            attribute: Attribute::Measurable(TestCriterion::A),
            value: if measured {
                Measured::Value(Value::new(1.0, "%"))
            } else {
                Measured::NotMeasured
            },
            method: Method {
                name: "m".into(),
                covered,
            },
            tested_to: Jurisdiction::Federal,
            attestor: Attestor::IndependentAssessor { id: "L1".into() },
            sampled: "2026-01-01".into(),
        }
    }

    fn std_requiring(reqs: Vec<TestCriterion>) -> Standard<TestCriterion> {
        Standard {
            jurisdiction: Jurisdiction::Federal,
            name: "s".into(),
            requires: reqs,
            limit: Value::new(1.0, "%"),
        }
    }

    #[test]
    fn coverage_gap_names_what_is_missing() {
        let gap = coverage_gap(
            &[att(vec![TestCriterion::A], true)],
            &std_requiring(vec![TestCriterion::A, TestCriterion::B]),
        );
        assert_eq!(gap, vec![TestCriterion::B]);
    }

    #[test]
    fn full_coverage_leaves_no_gap() {
        let gap = coverage_gap(
            &[att(vec![TestCriterion::A, TestCriterion::B], true)],
            &std_requiring(vec![TestCriterion::A, TestCriterion::B]),
        );
        assert!(gap.is_empty());
    }

    /// A test ordered but not run covers nothing.
    #[test]
    fn notmeasured_contributes_no_coverage() {
        let gap = coverage_gap(
            &[att(vec![TestCriterion::A, TestCriterion::B], false)],
            &std_requiring(vec![TestCriterion::A, TestCriterion::B]),
        );
        assert_eq!(gap.len(), 2, "an unrun test must not count as coverage");
    }

    /// No attestations at all is total gap, never an empty-set pass.
    #[test]
    fn no_attestations_is_total_gap_not_a_pass() {
        let gap = coverage_gap::<TestCriterion>(&[], &std_requiring(vec![TestCriterion::A]));
        assert_eq!(gap, vec![TestCriterion::A]);
    }

    #[test]
    fn notdetermined_is_neither_pass_nor_failure() {
        let e: Eligibility<TestCriterion> = Eligibility::NotDetermined {
            missing: vec![TestCriterion::B],
        };
        assert!(
            !e.is_failure(),
            "not-determined must never read as a failure"
        );
        assert!(!e.is_pass(), "not-determined must never read as a pass");
        let f: Eligibility<TestCriterion> = Eligibility::Exceeds {
            by: Value::new(1.0, "%"),
        };
        assert!(f.is_failure());
        let m: Eligibility<TestCriterion> = Eligibility::Meets;
        assert!(m.is_pass());
    }

    /// Tribal is first-class — and not equal to a State that happens to share its name.
    #[test]
    fn tribal_is_never_a_state() {
        assert_ne!(
            Jurisdiction::Tribal("N".into()),
            Jurisdiction::State("N".into())
        );
        assert_ne!(
            Jurisdiction::Tribal("N".into()),
            Jurisdiction::Territory("N".into())
        );
    }

    /// The absences are the design. A future edit that adds a price, a score, or a `b`
    /// field has to delete this test, which explains why it must not.
    #[test]
    fn the_shared_layer_carries_no_economics() {
        let a = att(vec![TestCriterion::A], true);
        let json = serde_json::to_string(&a).unwrap();
        for forbidden in [
            "price",
            "score",
            "rating",
            "rank",
            "reputation",
            "\"b\"",
            "token",
            "mint",
            "reward",
            "poul",
            "cap",
        ] {
            assert!(
                !json.to_lowercase().contains(forbidden),
                "the neutral layer must not serialise `{forbidden}` — it would make every \
                 consumer subordinate to one project's economics"
            );
        }
    }

    /// `Attestor` must have no variant that flattens self-reported into independent.
    #[test]
    fn attestor_has_no_verified_or_certified_boolean() {
        let all = [
            Attestor::SelfReported,
            Attestor::IndependentAssessor { id: "x".into() },
            Attestor::Certifier { body: "y".into() },
            Attestor::Counterparty,
        ];
        for a in &all {
            let j = serde_json::to_string(a).unwrap().to_lowercase();
            assert!(!j.contains("verified"), "no Verified variant");
            assert!(!j.contains("\"certified\""), "no Certified boolean");
        }
        // and self-reported does not serialise the same as an independent assessment
        assert_ne!(
            serde_json::to_string(&all[0]).unwrap(),
            serde_json::to_string(&all[1]).unwrap()
        );
    }

    #[test]
    fn round_trips() {
        let a = att(vec![TestCriterion::A], true);
        let j = serde_json::to_string(&a).unwrap();
        let back: Attestation<TestCriterion> = serde_json::from_str(&j).unwrap();
        assert_eq!(a, back);
    }
}
