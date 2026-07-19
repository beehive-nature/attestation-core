# attestation-core

The common shape of **who says so**.

An attestation is a claim about an attribute, made by a party, by a method with stated
coverage, against a jurisdiction's standard, on a date. That structure turns out to be the
same in domains that have nothing else in common — a hemp lot with a certificate of
analysis, a health record with a consent, an event with a fire-marshal occupancy permit.

This crate is those five facts. Your domain supplies the sixth: **what is being attested
to**, as the `C` type parameter.

## The load-bearing idea

**A measurement made against the wrong question is not evidence about this one.**

`Eligibility::NotDetermined` exists because a certificate that did not cover what a standard
requires proves *nothing* about that standard — not passage, and not failure. Collapsing it
into a failure is a false negative; collapsing it into a pass is worse. The honest answer
names what is missing, and `coverage_gap` checks it **before** any value is read.

## Non-capture

**This crate belongs to no consumer and privileges none.**

- **Permissively licensed** — MIT OR Apache-2.0. Fork it, vendor it, embed it, republish it.
  No permission required, no attribution to any project required beyond the licence terms.
- **Its repository location implies nothing.** It is hosted in the `beehive-nature`
  organisation for convenience and bus-factor reasons. That confers no ownership of, no
  authority over, and no priority among the projects that depend on it.
- **No consumer depends on another.** This layer knows about none of them, and the
  dependency graph is one-way by construction.
- **It imposes no economics.** There is no token, no reward, no cap, no reputation and no
  proof-of-personhood in these types, and a test asserts their absence. A shared layer
  carrying one project's economics would make every consumer subordinate to that project.

The test of neutrality is not where a repository sits. It is whether a consumer could
continue if the host organisation vanished tomorrow. With a permissive licence and published
source: **yes, by anyone, without asking.**

## What it deliberately does not contain

No price, no score, no rating, no rank. Aggregating attestations into a single number
destroys the provenance the model exists to preserve — sort by an attribute if you like, but
this layer will not decide what "better" means.

No `Verified` variant and no `Certified` boolean on `Attestor`. Those would let a
self-reported figure render identically to an independent assessment, which is the exact
collapse this crate exists to prevent. `SelfReported` is honest and useful; most of
agriculture and most of event operations run on it.

Each absence has a test. Removing one deletes the explanation for why it must not exist.

## Licence

MIT OR Apache-2.0, at your option.
