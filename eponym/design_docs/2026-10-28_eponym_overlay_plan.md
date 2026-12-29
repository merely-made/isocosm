# Eponym overlay: driving on Cosmograph and the played loop

**Status · 2026-12-24:** E3.2 covers repair and redress (1440), the journal (1443), tests and judges (1444) and how requests reach people (1445). Design, not played acceptance.

**Status · 2026-12-20:** B4 and J2 replace the current injury handoff and per-step world construction. Proposed engineering, not a new strike policy.

**Status:** 2026-10-28: cut from `2026-09-25_eponym_overlay_plan.md` and
`2026-07-30_paredros_founding_plan.md`, which are archived in `archive_docs/2026-10-28/`,
and from the open items of `DOC_README.md`. Built: the Eponym side of the overlay contract
(`shared/cosmograph-overlay/src/eponym/`: act, actuation, agree, ask, checkpoint, handoff), and the
E2 families moved onto native Cosmograph (`eponym-world`, `eponym-social` and `eponym-identity`
no longer exist; `eponym/crates/` holds `eponym-client`, `-motion`, `-play`, `-sortie`).
Open: E3 (driving on Cosmograph, with the folded functional-loops and memory lanes), E4 (headed,
two-peer, end to end), and the charter's open design as questions.

**For:** embodied play in the Isocosm campaign over Cosmograph: E3, E4 and the lanes ruling 801 folded into E3
(session and contact, death and continuation, strike quality, material work, memory and
recall), plus the carried headed findings, save defects and the founding charter's open
questions.

Not here: the sim's schema, processes and families certification (`sim`); arrived-outsider
reserve accounting (`sim`, with E3's body admission gate); body overlap in movement (`bodies`);
view-selection and other speed bars (`sim-execution`); the resident surface, atlas and
atlas-slot work (`place-graph-engine`); glyph canon and journeys (`wing-organs`); the hagiograph's
promotion test (`wing-organs`); the VTT (`vtt-overlay`).

## Decisions

- **D1, combat is one system: what the player does by hand becomes what the character does alone (2026-11-12), applies 1056:** Mark's ruling, given as five points:

  1. "Manual and automatic are one system. Directional combat the player does generates the techniques and styles the character then uses on its own (applies case 1056: a driven creature learns from its player)."
  2. "Techniques are a vocabulary that expands as combat gets more complicated. Techniques and abilities available to the player expand and can be modified as you get better at combat. Not a fixed list, not freeform capture."
  3. "The number of techniques you can keep is limited. To purposefully revisit one you must record it (journal, paper, pencil) or teach it to a companion."
  4. "A character that is auto-fighting may instinctually remember bits of older moves where they are part of its newer techniques. So developing and generating new techniques recycles the old, and what to keep is a meaningful choice."
  5. "Hits resolve at step grain in the sim (which technique, when); the GPU animates and blends. Co-op carries technique choices, not swing geometry."

  How it sits with the records. A technique dropped from the kept set fades as any memory does unless a physical note or another mind holds it (Record 3: "physical notes (journals, diaries) do not fade"); recording and teaching are the notes and teaching of `mesocosm-overlay` M3.7. Point 5 is `sim-host` D8 applied to a fight: the sim decides which technique lands and when, in whole steps, and physics on the GPU is how it looks between them; peers receive the choices. Owed, and placed in E3.8 below: a technique vocabulary built from parts; intentions that persist across steps; imitation of the player; and the kept-set limit. *Amended the same day:* Mark asked "any way i can get strike quality?", and to the answer below and the offer to add "how well" to point 5, "you can edit the docs". So point 5 reads: hits resolve at step grain in the sim (which technique, when, and how well); the GPU animates and blends; co-op carries technique choices and their quality, not swing geometry. Strike quality survives point 5. Ruling 232 keeps the strike resolver in the foreground, handing its harm back, and `sim-host` D8 lets the foreground propose an outcome the sim checks and records. So a hit can carry three recorded terms: which technique, at which step, and how well. Played by hand, the foreground measures quality from the actual contact (timing, placement, speed) and proposes it; the sim admits it within the range that technique and body allow. Fighting alone, quality is sampled from the character's skill under a saved generator identity, as B3 already requires. Peers carry the technique choice and the quality number, never the geometry. B3's comparison still runs; its contact-driven policy becomes a proposer of quality, no longer the decider of a hit.

  Links: area Eponym · draws on 1053, 1056, record.3 · plans eponym-overlay · summary Manual and automatic combat are one system: directional play generates a limited, expanding vocabulary of techniques the character then uses alone; hits resolve at step grain and the GPU animates.

- **D2, simplify the wound handoff (2026-12-20), applies eponym.2.** Asked to choose a second damage scale, Mark: "this all feels overly complex." This is feedback on complexity, not a choice of formula. B4's simplification is a reading.

  Links: area Eponym · draws on 123, 232, 469, 767, eponym.2 · summary Keep the hit location without introducing an additional wound model.

- **D3, the journal (2026-12-24), new, Eponym 5; promoted to case 1443.**

  Links: area Eponym · draws on 1443 · summary Following a lead, request or commitment makes no promise.

## Constraints

- **E3 is built only on Cosmograph, with no prototype over `Session`** (ruling 239). E3 opened
  without waiting for Mesocosm's M3 (798, amending 231), side by side with the VTT. From:
  `archive_docs/2026-10-28/2026-09-25_eponym_overlay_plan.md:268`, `:288-289`.
- **No game-side authority.** Telling manners other than plain tellings and bearer notes "still
  require native capabilities rather than a game-side authority." From:
  `archive_docs/2026-10-28/2026-09-25_eponym_overlay_plan.md:24`.
- **Done-conditions are draws from a declared space, never fixtures** (ruling 15), and every
  moved file stays within the 600-line ceiling. From:
  `archive_docs/2026-10-28/2026-09-25_eponym_overlay_plan.md:241-243`.
- **Two players' creatures are peers in one world** (185, 242: two peers in E4). From:
  `archive_docs/2026-10-28/2026-09-25_eponym_overlay_plan.md:277`.
- **A death ends a life, not the world**: an arriving outsider is native arrival (238).
  From: `archive_docs/2026-10-28/2026-09-25_eponym_overlay_plan.md:312`.

## Phases

### E2. Absorption closeout
The families moved: bodies, places, lives and rounds, standing and asks, knowledge, glyphs,
fights and technique (order ruled in 239). No per-family closeout is recorded.
- Done when: "the family runs in Cosmograph under its process definitions, conserves its accounts
  and replays identically, its Eponym tests are ported or replaced by draws, every moved file is
  within the 600-line ceiling, and `eponym-world` or `eponym-social` no longer owns it."
- Needs: `sim` families certification (the knowledge family under S3)
- Rulings: 192, 239
- From: `archive_docs/2026-10-28/2026-09-25_eponym_overlay_plan.md:260` (and §5 E2).

### E3.1. Driven life and succession
At the shared table (1267 and 1285), an eligible seat can drive a life while a
GM uses the board and another seat attends a lineage. Check that succession
and an agreed change of body preserve other seats' subjects and grants.
An outside character's travel and work use the same elapsed encounter time
as everyone else. E3.8's real-time strikes remain optional under 1254.

Complete first-life founding and start time, bonded succession through native `Take` (779), and
creative control; keep accepted motion in the game and patch placement native.
- Done when: "an uninterrupted played life and its successor replay through the same contract
  and the same native history."
- Needs: E2
- Rulings: 186, 235, 238, 239, 779
- From: `archive_docs/2026-10-28/2026-09-25_eponym_overlay_plan.md:18`.

### E3.2. Asks, knowing and fights
Refusals about work and about the asker, counters and agreements with pointable premises;
write and find bearer notes and filter survival by knowing; sizing up, yield and escalation
through native harm. The adapter admits plain tellings and the mind's Observe, Claim and Correct
records. Eponym's epistemic layer (771) observes the deed log by `SubjectId`; native `social/`
and `knowing.rs` now exist, and whether they cover it is to be confirmed here.
- Done when: the journal and repair checks below pass, and the E3 whole
  condition covers refusals, agreements, knowing and fights.
- Needs: native capabilities for other telling manners and bearer notes; E3.1
- Rulings: 60, 63, 67, 116, 117, 118, 127, 130, 221 to 223, 241, 767 to 771, 778, 779, 1440, 1443 to 1445
- From: `archive_docs/2026-10-28/2026-09-25_eponym_overlay_plan.md:24`;
  `archive_docs/2026-10-28/2026-10-08_families_reexpression_plan.md:190-192`.

#### Quests in the journal

**Cases 1443 to 1445.** Follow leads, requests and commitments without
promising anything. Requests arrive directly, by word of mouth or through
public calls by people and institutions. Terms can differ and specify
what counts and who judges. [Everyday lives](../../design_docs/2026-12-13_everyday_life_plan.md#from-a-purpose-to-a-request)
owns the shared mechanics, including what happens when the player is away.

**Reading, not ruled.** A quest is a connection the character can make
between something they know, something at stake and something they might
do. Eponym presents that connection. Cosmograph decides whether anyone
made an offer, accepted terms, acted, learned the result or paid. An
opportunity can begin in a ruin or with a broken promise just as readily
as with a conversation. The journal does not need an NPC to assign it.

| What I have | What puts it there | What I can do |
| --- | --- | --- |
| Lead | A discovery, testimony, unanswered question, discrepancy or opportunity this character can identify | Inspect the evidence, ask someone, visit, investigate, pursue my own purpose or leave it alone |
| Request | A known appeal, invitation, referral or public call, attributed to the source that reached me | Check current terms, offer another way, seek help, negotiate, accept or decline where entitled |
| Commitment | A purpose I have acted on or an obligation I have actually assumed | See who depends on me, what counts, who decides, what I can still do, costs, time and any way to renegotiate, withdraw or dispute |

These are overlapping readings, not steps. A direct promise can start
without a lead. A discovery may never become a request. Accepting one
person's offer need not settle another's concern. Helping unasked can
remove a need without making anyone a debtor. A person can act against
someone else's plan for a purpose of their own. Refusing a job does not
adopt its opposite.

**Journal input and output.** Read through the played body's knowledge and
control. Project an entry from the known source handles, speaker or party,
subject, relevant place, dates, which terms were actually heard, evidence
for each claim, known changes and available interactions. Keep following,
grouping and the player's wording separate from accepted history. A written
in-world note follows the existing note rules. Preserve disagreement and
the date of a report. When two accounts may concern the same loss, show
the relationship the character can infer. Do not join them by a secret
identity and reveal the answer.

- **Where the player meets it.** A conversation, inspected trace, message
  or public notice can open the same account as the journal. Show what
  changed, why this character thinks so and whom they could approach.
  Highlight real commitments, consequences for known people, urgency,
  new information and followed matters. Group repeated tellings and routine
  events. Explain why something surfaced. Settings can change prominence
  without changing a person's need or the route a report took.
- **What following does.** Follow or stop following without posting an
  ask, adopting a goal, inspecting a remote subject or advancing time.
  A pin may mark a known place or last report, never a hidden person's
  live coordinates. Keep private entries independent for two players.
  Preserve each life's knowledge boundary on succession and across saves.
- **What taking action does.** Send ordinary asks, counters, agreements,
  travel, work, testimony and transfers through the existing game adapter.
  Recheck changed premises at acceptance. Use the actual act as the
  witness for a new commitment. Record participation in every known goal
  deliberately served. Acting on a public request does not disclose or
  transfer the issuer's private goal. A possible approach is a suggestion,
  not a compulsory sequence.
- **What closes.** Show the last known condition, promise, judgment and
  outstanding payment separately. A repaired roof may coexist with a
  disputed bill and an angry owner. An obsolete report can motivate a
  wasted trip until corrected. A problem that recurs after settlement can
  have a new cause. Keep references to the past without reopening paid work.
  Show new consequences when learned. Don't force every aftermath into a
  sequel or wait for a conversation with the original requester.

**Adapter boundary.** Extend the existing Eponym intent and reading paths.
Separate a read of possible terms from actually addressing someone. Name
the request and revision in a response, the accepted obligation in a
performance claim, and the authority and supporting evidence in a judgment.
Return only what the acting character may know. Keep the table's DM powers
to take up, drop or reshape hooks out of these actions. Reuse the same
underlying acts for other people. Where a playable verb is missing, expose
the unmet need truthfully rather than offering a button that marks it done.

**Proposed interface.** Extend [the overlay's existing intents](../../shared/cosmograph-overlay/src/eponym/mod.rs)
and [proposal](../../shared/cosmograph-overlay/src/eponym/ask.rs), not the
edition rules. The play adapter resolves handles and rechecks the current life.
Give the client a read model and send actions back through the session.
Illustrative fields, not Rust declarations:

```text
JournalEntry = known subject + dated accounts + disclosed stakes
             + known requests + my commitments + findings + open balances
             + available actions with their stated premises
Follow       = life + local entry reference + display preference
Respond      = actor + known request and revision + (accept | counter | decline)
ClaimWork    = actor + clause + cited acts or outputs + quantity or interval
Judge        = acting authority + clause + evidence + finding and reasons
```

Follow belongs to the player's view. Respond, ClaimWork and Judge name
proposed acts, never writes to a journal status. At the point of promising,
show the exact offer being accepted, including who may judge it and what
the character would owe. A private purpose can also be served by an ordinary
act without speaking to anyone. Keep that purpose out of the recipient's
account. A newly disclosed error revises what the journal can say, not what
the player was told at the time.

**Done when** two characters can hear different terms for one problem and
compare them in play without the journal settling the discrepancy. Follow,
unfollow and reopen without changing world facts. Check a self-directed
inquiry, a declined request later met by someone else, rival commitments,
a joint expedition and an accepted job later disputed. In each, compare
what the player can explain with what the character has learned. Hide one
witness, change one term, let a rival finish offstage, then repeat after
death, succession and reload. A lead must not disclose a private plan, a
hidden death or the solution through its wording, grouping or disappearance.

#### Repair and redress

**Case 1440.** A workshop can stop qualifying as a workshop. Its owner can
prioritize restoring it, including while the player is elsewhere. Coming
back to find the work finished does not mean the owner forgave the damage.
They might ask for money or help. This is one source of quests among many.

**Reading, not ruled.** Use [Cosmograph's room readings](../../mesocosm/design_docs/2026-10-28_sim_plan.md#rooms-and-facilities),
projects, knowledge, deeds and agreements. Eponym makes the owner's reasons,
asks and choices playable. A quest is a way of presenting an unresolved
situation, not the authority for the state of the room.

- **Notice a loss.** Connect the prior use, missing conditions, affected
  work or shelter, location, affected parties and cause if known. Distinguish
  discovering a breach from knowing who made it. A witness can report a
  culprit and be wrong. Keep the owner's belief separate from the world
  record and from what the player has learned.
- **Choose a response.** Weigh the interrupted need, urgency, commitments,
  safety, available labour and materials, alternatives and relations. A
  repair competes with other work. Compare closing a breach, replacing a
  facility, moving the work, hiring help, asking the responsible party or
  tolerating the loss. A remedy names the conditions it means to restore,
  not a pristine copy of the old building.
- **Do the work.** Reserve and spend through the same projects as anyone
  else. Recheck the shortfall before each commitment and on resumption.
  If someone else fixed it, stop redundant work and release unused inputs.
  If a different repair suffices, recover the use without erasing hand
  edits. Unattended progress belongs to elapsed world time. Coming back
  reads the result; it never triggers an instant repair.
- **Settle separately.** Track the incident, evidence, actual contributors,
  losses, costs, demands, offers and any accepted obligations. Repair can
  satisfy a request for work while compensation or resentment remains.
  A demand alone creates neither an agreed debt nor certain guilt. Payment
  need not repair the building. Update or withdraw affected asks when their
  premises change; do not charge twice for one repair. Show the reasons
  available to this character, including refusals and corrections.

**Done when** the same damage can lead to player repair, owner repair during
absence, a delayed job for lack of stock or an alternative arrangement.
Compare with damage that preserves the use and with an unknown culprit.
Return after partial and completed work. Verify the actual expense, current
use, owner's knowledge, remaining grievance and any ask separately after
reload. A wrongly blamed character can contest the account. A stale request
must not spend resources again. Case 1444 governs the wider terms above.

### E3.3. Folded loops and memory (ruling 801)
Ruling 801 folded the functional-loops and memory plans into E3; their lanes follow. Also here:
T2's product receipt when Mere's T2 lands. "Draw-based and headed certification are not
done-conditions of this phase." E4 takes the headed and two-peer halves.
- Done when: the lanes below
- Needs: Mere's T2 (external); native items (776) and rules-pack crafts (778)
- Rulings: 776, 778, 801
- From: `archive_docs/2026-10-28/2026-09-25_eponym_overlay_plan.md:30`, `:291-380`.

### J1/S1. Session and contact
Natively: a wound is checkpoint 10's cell loss (767); the motion and strike resolver are
`eponym-play`'s (232, 233); a save is the native session log beside the admitted anatomy
snapshot (777).
- Done when: "one played sophont moves through contact, suffers a fall, loses capability and is
  inspected with the same identity, revision and item locations; a duplicate effect cannot
  injure twice; a save resumes injury, terrain, agreements, recall, control and interrupted work
  from one cut, the next accepted actions matching uninterrupted play; and an injected partial or
  corrupt save never partly replaces live state."
- Needs: the native vigour question (Questions)
- Rulings: 232, 233, 767, 777
- From: `archive_docs/2026-10-28/2026-09-25_eponym_overlay_plan.md:303`.

### S2. Death and continuation
Beyond E3.1's succession clause: a dead subject cannot act; changing who is played neither
transfers property nor rewrites what others remember; the previous life's remains, custody and
commitments persist; the hagiograph can remember a life that never became legendary. No bonded
companion: ruling 238's answers (an arriving outsider is native arrival,
`shared/cosmograph/src/arrival.rs`).
- Done when: not stated beyond the clauses above; owed
- Needs: E3.1; the hagiograph (`wing-organs`)
- Rulings: 186, 238
- From: `archive_docs/2026-10-28/2026-09-25_eponym_overlay_plan.md:312`.

### B3. Strike quality
Compare three policies over the same recorded contact cases before one is accepted:
contact-driven, quality-weighted (the recommended experiment), and an attack-roll adapter. An
uncertain outcome is sampled under a saved RNG identity, never rerolled by reload, frame rate or
limb order. Mark picks the policy.
- Done when: "the comparison's distributions, monotonic response to quality, defender agency and
  exact replay are receipted and Mark picks the policy."
- Needs: recorded contact cases; J1/S1
- Rulings: 96, D27
- From: `archive_docs/2026-10-28/2026-09-25_eponym_overlay_plan.md:319`.

### B4. Keep the struck part

Cases 123, 232 and 767 require a foreground blow with native consequences.
Case 716 draws a part for a hazard. A resolved intersection is not that
hazard. Remove the path from a located strike through a total and a partless
wound. Do not keep it as an alternative for the borrowed mode.

**Reading, not ruled: pass the hit through.** The strike resolver already
returns the part, quality and harm. The wound command already accepts a
part. Connect those two facts. Keep the existing conversion to native
injury and the vigour rule. Remove the partless draw for an aimed hit.
B3 still owns uncertainty about success. B4 adds neither a second physics
calculation nor another damage setting.

In `contract/mode/actions/combat.rs`, admit actual hits in order, once.
A miss contributes nothing. Charge the named part only for cells it can
lose. A sever is not a second payment for the same loss, and must not
cancel a different wound in the volley. Reject stale targets rather than
moving the wound elsewhere. Preserve equipment and fragment transfers.
Peers replay the result, not a reconstruction of the swing.

**Play.** In both the standalone client and borrowed seat, the actual
remaining support, grasp, usable technique, reach and burden determine
the next legal motion or ask. Apply the same constraints to a technique
learned by imitation. A companion may remember its intention, but must
find a viable replacement or refuse it. Show the player observable loss
of function and why a technique is unavailable, within the seat's rights.
Preserve the difference between losing the means to act and choosing not to.

**Done when** two targets with the same living cell count and differently
exposed parts receive the correct distinct persistent injuries. Include a
nonsevering strike, multi-hit mixed volley, two hits at the same support,
armour, a detached weapon, a truly unlocated hazard and duplicate requests.
Reorder part storage; save, rejoin, change camera, fight autonomously and
cross to the board. Compare the admitted part, balances, resulting options
and visible attribution. A deliberately substituted equal-sized part fails
even if total damage and silhouette still agree. Deducing location from
a later animation does not count.

### J2. Keep a collision neighbourhood alive

The persistent neighborhood feeds the [shared motor](../../design_docs/2026-12-28_composition_and_behavior_plan.md#m-developmental-control).
An accepted drive and an autonomous act supply different aims to the
same local controllers. Keep consent, refusal and revocation here. A
revocation cancels further input, not settled work or learned history.

Retire the mover's fresh `BodyWorld` and repeated fixed box of terrain
lookups. Borrow the live host neighbourhood under
[H22](../../design_docs/2026-12-07_hunks_plan.md#h22-motion-without-spectator-effects).
One owner applies a fixed step; multiple queries cannot advance it.
Predict swept bounds including accelerating supports, extended limbs, carried
loads and joints. Refresh dirty matter and topology before any query, including
a zero-time pick. Refuse or extend an uncovered sweep before committing it.
Keep the sim free of Rapier and keep the existing handback authority.

Nothing in Eponym steps a loose piece yet, so what a player cuts free hangs
where it was cut (found 2026-12-28). The bodies, hits and wounds of
[falling debris](../../design_docs/2026-12-28_falling_debris_plan.md) are what
a collapse here should call.

**Done when** a stair, doorway, collapse underfoot, cooperative carry and fast
cross-border strike agree across rebases, split/merge, cold and retained
queries. Include two viewers and independent actors in the same neighbourhood.
Report new world constructions, changed colliders, substeps, contact
continuity and total step cost. Unmodified terrain is not rebuilt per mover.

### T1 and T3. Material work
T2 (one edit reaching collision, navigation and rendering at one revision) is the place graph's
SP4 in `isometer-space`, with nisus at SP6; Eponym's share is that its walking, sight and scene
read the edited revision.
- Done when: T1: "one creature gathers, carries and places material with provenance, cannot
  spend it twice and resumes interrupted work, an autonomous creature using the same command
  boundary." T3: "work is interrupted and resumed by an eligible subject, refusal is a complete
  outcome, and another creature answers an observed loss or benefit without a script."
- Needs: `place-graph-engine SP4` and `SP6`; items inert (776) and crafts as rules-pack keys
  (778); the crafting question
- Rulings: 314, 776, 778
- From: `archive_docs/2026-10-28/2026-09-25_eponym_overlay_plan.md:326`.

### F3b1. Evidence into answers
Recall is E3's; the background is the sim's (771; `shared/cosmograph/src/reach.rs`, `knowing.rs`).
Personal opinion addresses the character (1271). Check two characters of one
player against the same observer. A report about their relationship can affect
the observer once received. Its source must be inspectable in the answer.
- Done when: "every admitted observation points at an accepted event and never precedes it; an
  affected subject receives it by an explicit policy and an excluded one does not; an answer's
  support resolves to real entries and its explanation names the event or belief revision
  without inventing certainty; norm and standing revisions take part in the answer,
  observer-relative and pointable; a correction changes only later answers of those who receive
  it; and replay gives identical ids, beliefs, premises and hash."
- Needs: `sim` reach and knowing
- Rulings: 771, 801
- From: `archive_docs/2026-10-28/2026-09-25_eponym_overlay_plan.md:346`.

### F3b2. Episodic memory and bounded recall
- Done when: "one event stream yields the same episodes and recall order for every subject; hot
  recall stays within configured global and per-subject budgets, archive within its quota; pinned
  and recently retold episodes survive eviction, and eviction changes no decision; forgetting is
  the record's decay (129, 131), replayed exactly; and a corrupt, foreign or over-budget
  reference is rejected atomically."
- Needs: the salience and budget question (Questions)
- Rulings: 129, 131, 801
- From: `archive_docs/2026-10-28/2026-09-25_eponym_overlay_plan.md:346`.

### Long-lived saves
Eponym's only until the sim's record replaces the histories it measures.
- Done when: "a checkpoint restores exactly from its base and reachable deltas and refuses a
  broken hash or missing base; publication and crash recovery are atomic; aggregates keep
  obligations, corrections, provenance and pins; and an unattended-years receipt projects
  storage over drawn populations (ruling 15)."
- Needs: the save-identity question (Questions)
- Rulings: 15, 801
- From: `archive_docs/2026-10-28/2026-09-25_eponym_overlay_plan.md:346`.

### F3b3 and F3b4. Preferences, retelling, promotion and manifestation
- Done when: "dispositions and their changes replay with their sources pointable; a retelling
  points at its source memory and speaker and reaches only its listeners; contradictions stay
  visible; promotion is the hagiograph's test (ruling 4), traceable, deterministic and bounded;
  and a manifestation is a proposal the world-conditions owner admits, retelling alone never
  mutating terrain."
- Needs: the hagiograph (`wing-organs`); a world-conditions owner for manifestation (parked,
  `wing-organs` D1)
- Rulings: 4, 801
- From: `archive_docs/2026-10-28/2026-09-25_eponym_overlay_plan.md:346`.

### E3.4. Real-time zoom
Case 1161 adopts the shared L10 live/sprite hybrid: projected size and held
detail choose the representation, with slower local-pose image refresh farther
out and current root transforms every frame. Eponym owns quality presets and
which inspected actors request live detail. Combat/contact resolution and
native stepping continue to read authoritative bodies, independently of the
cached image. Integration uses the shared camera and cache; its gates live in
`mesocosm/design_docs/2026-10-28_orthographic_voxel_presentation_plan.md` L10.
Acceptance includes close interaction, inspection, camera changes, cache
invalidation and rapid zoom reversal, with unchanged native outcomes across
quality settings and measured promotion/refresh peaks. The current probe
does not close this product's real-time zoom or resident-ground obligations.

Real-time zoom is not established: uncached footprint selection is too slow per new view at the
actual 1280x720 camera. The far native footprint requests more bricks than the atlas has slots
(the resident-surface work is `place-graph-engine`'s), and three feature-only paging, travel and
retarget tests remain open; an all-feature compile does not certify their runtime.
- Done when: not stated for real-time zoom; owed. Any time bar for it is `sim-execution`'s
  (Speed bars).
- Needs: the card-sized atlas cap (ruling 289, "rides with the defect's fix");
  `place-graph-engine`
- Rulings: 289
- From: `archive_docs/2026-10-28/2026-09-25_eponym_overlay_plan.md:11`; `eponym/design_docs/DOC_README.md:45`.

### E3.5. Sortie hazard recalibration
Eponym's preserved 4/6 sortie result is qualified by the unchanged scene's absent hazard,
which "must be recalibrated."
- Done when: not stated; owed
- Needs: -
- Rulings: -
- From: `design_docs/archive_docs/2026-10-28/2026-09-25_vtt_overlay_plan.md:38-40`.

### E3.6. Game save and take
`GameState::save` on a game whose participant has taken up a subject writes a save its own
restore refuses (`StateDiverged`), because the take is a control fact the bare game log omits
(the Session save carries it). Nothing in production calls it that way; "the fix is not yet
chosen."
- Done when: not stated; owed
- Needs: -
- Rulings: -
- From: `archive_docs/2026-10-28/2026-09-25_eponym_overlay_plan.md:480`.

### E3.7. Owned-stock and spread-founding source
The source for owned stock and spread founding (846, 849, 850) was recorded as uncompiled and
untested under 826: "compiler/tests/fixtures/probes/tuning remain deferred 826"; "full E3/C11
acceptance remains open."
- Done when: not stated; owed (full E3/C11 acceptance)
- Needs: ruling 826's deferral lifted
- Rulings: 826, 846, 849, 850
- From: `archive_docs/2026-10-28/2026-09-25_eponym_overlay_plan.md:540`.

### E3.8. Techniques: one combat, by hand and alone (D1)
The [personal policy](../../design_docs/2026-12-28_composition_and_behavior_plan.md#l-adaptive-policies)
can retain a technique while the current grip makes it impossible. Check
a release under load, a missing actuator and a restored grip. Reuse the
binding, effort and outcome from J2 and native harm, not animation events.

The four things D1 leaves owed. A technique is composed from parts (a direction, a limb or held thing, a timing, a follow-on), so the vocabulary grows by combination as fights grow more complicated and a technique can be modified; it is neither a fixed list nor a recording of raw input. An intention persists across steps, so a technique of several steps is one choice the sim carries through (the creature minds brief's "persist intentions through their constituent actions"). The character imitates its player: directional combat by hand yields the techniques it then chooses alone (1056). A character keeps a limited set; one it drops fades (Record 3), surviving only as the parts newer techniques share, unless it was written down or taught (`mesocosm-overlay` M3.7).
- Done when: over seeded fights nobody chose, a technique performed by hand appears in the character's own choices when it next fights alone, and not before; two techniques sharing a part are both recalled more readily than one sharing none; a set at its limit refuses a new technique until one is dropped, and the dropped one is gone after its fade unless a note or a companion holds it, from which it can be relearned; a technique of several steps resolves as one recorded choice with a hit at a named step and a recorded quality; a better-timed and better-placed strike by hand records a higher quality and does more harm, within the range the technique and body allow, and a proposed quality outside that range is refused; two peers given the same technique choices record the same hits while their drawn motion may differ (`sim-host` D8); every run replays.
- Needs: `mesocosm-overlay` M3.6 (built) and M3.7; E3.2's native harm; `sim-host` D8's admission of outcomes
- Rulings: D1; 1053, 1056; Record 3; `sim-host` D8

### E3. Driving on Cosmograph (whole)
- Done when: "a played sophont is driven on Cosmograph, its acts resolved by what its body affords;
  an ask is refused about the work, refused about the asker and countered, each with its
  premises pointable; a note written is later found by another; a fight is sized up and ends
  there, and another escalates and ends by a yield or a side spent; a death is followed by a
  succession the player chose among bonded companions; survival shows only what the creature
  knows; and a seeded run replays to the same hash."
- Needs: E2; E3.1 to E3.3
- Rulings: 231, 239, 798
- From: `archive_docs/2026-10-28/2026-09-25_eponym_overlay_plan.md:268`.

### E4.1. Headed findings
To look at and tune in a headed run: the torch's brightness (`TORCH_INTENSITY` was set against
the CPU falloff it replaced; shadows stay off until the testing pass, case 749); healing and
starvation (rest keeps wounds under the existing zero-healing law).
- Done when: not stated; owed
- Needs: a headed run
- Rulings: 749
- From: `archive_docs/2026-10-28/2026-09-25_eponym_overlay_plan.md:474`.

### E4.2. Physical keyboard and mouse acceptance
Acceptance of the session host with a real keyboard and mouse.
- Done when: "open until a person runs it. E4's headed loop is where it is taken."
- Needs: E4
- Rulings: -
- From: `archive_docs/2026-10-28/2026-09-25_eponym_overlay_plan.md:458`.

### E4. The played loop (W5's done-condition for Eponym)
- Done when: "from a seed nobody chose and a start the player picked, the headed host lives one
  named life end to end on Cosmograph: a home made or joined, asks agreed and refused, a fight,
  notes written and found, a death and a succession, then the successor's life continuing in the
  same history; two players' creatures live in one world over the session lane, peers to each
  other (rulings 185, 242); survival and creative modes both work; the receipts replay on both
  peers to the same hash; and the fungible agree in distribution within the world's stated
  tolerance (ruling 113)."
- Needs: all of E2 and E3; E3.4; the session lane (`session-network`); `sim-host` host
  acceptance
- Rulings: 113, 185, 242
- From: `archive_docs/2026-10-28/2026-09-25_eponym_overlay_plan.md:277`.

## Deferred and parked

- **Work and agreement terms beyond the built keys**: E3.2 and cases 1444 to
  1445 settle the need for performance tests, judges and circulating terms.
  Their representation is still open. The current adapter takes only asked
  grade, danger, danger cap and offered share within `u8`; it refuses unknown,
  duplicate or overflowing terms. Rulings 63, 67. From:
  `archive_docs/2026-10-28/2026-09-25_eponym_overlay_plan.md:40`.
- **World conditions (surgery and magic)**: parked (`wing-organs` D1). From:
  `archive_docs/2026-10-28/2026-09-25_eponym_overlay_plan.md:338`.
- **Glyph marks in the scene, a real canon, durable journey persistence**: the scene half is
  `orthographic-voxel-presentation` far marks (L10); canon and journeys are `wing-organs` G3 and
  G4, parked (`wing-organs` D1). From:
  `archive_docs/2026-10-28/2026-09-25_eponym_overlay_plan.md:464`.
- **Sky creatures, a later scale experiment**: done when "one organism has a coherent coarse
  lifecycle, produces an observable local effect, and responds to one local action without
  duplicating its state on approach or departure." Walking settlements, piloting, a disc world,
  varying gravity, moving habitats and world-supporting organisms each need their own evidence;
  "First prove that one unfamiliar rule makes an ordinary place interesting to inhabit." From:
  `archive_docs/2026-10-28/2026-07-30_paredros_founding_plan.md:508-531`.
- **Structurally different worlds**: initial rules from a small curated set (for example an
  atmospheric-charge world or a resonant-material world), each changing at least one ordinary
  activity and one dangerous encounter and discoverable before survival depends on guessing;
  products declare support for a world's mechanisms and missing ones get an explicit admission
  result. Illustrative, "not implemented world types." Waits on world conditions (279, see
  `sim`). From: `archive_docs/2026-10-28/2026-07-30_paredros_founding_plan.md:325-347`.
- **First design fixtures**: the damaged crossing, and "one line, three lives" (crossing keeper,
  marsh surveyor, displaced repairer); later, a tradition before and after a historical
  disruption. From: `archive_docs/2026-10-28/2026-07-30_paredros_founding_plan.md:480-537`.

## Questions for Mark

- **Location resolved, calibration unchanged.** D2 withdraws the proposed
  three-way scale choice. B4 carries the struck part into native injury.
- **Native vigour.** Until it exists the handoff's `vigour_drained` is calibrated to lost cells by
  the foreground, preserving 767's whole-body harm conversion; severing lowers to a wound through
  the whole part; minor, serious and crippling part wounds "refuse explicitly; their native
  semantics remain open with checkpoint 10 and E3." Reading, not ruled. Rulings 123, 232, 767.
  From: `archive_docs/2026-10-28/2026-09-25_eponym_overlay_plan.md:33`.
- **What a save is.** `eponym_client::equipment_store` still has no caller: an immutable series
  of published saves, versus the session's one mutable `session.save`. It "was left as a ruling,
  not a retirement; it is E3's to put." From:
  `archive_docs/2026-10-28/2026-09-25_eponym_overlay_plan.md:459`.
- **Memory inputs.** "Still Mark's, from the memory plan: the initial salience inputs, the first
  recall budgets, and the minimum stable reference vocabulary shared with the hagiograph." From:
  `archive_docs/2026-10-28/2026-09-25_eponym_overlay_plan.md:375`.
- **The crafting choice** (2026-10-12 inventory). `ItemKind::mass_mg` (250/100/900 mg) and
  `lay_items` (MEAL 40 mg, empty ledgers for dressing and scrap) are distinct readings;
  `founding.rs` maps soil and rock both to `world:soil`; `Provenance::Made(Id)` has no
  manufacture constructor; `Social::Exercise` has no material progress or resumed-project
  state. "The next crafting choice must settle authored inputs/output/costs, retained progress,
  spend or reservation timing, and another eligible subject's resumption before that source is
  placed." Rulings 95 to 98, 776 and 778 do not settle recipes or progress. From:
  `archive_docs/2026-10-28/2026-09-25_eponym_overlay_plan.md:497`.
- **Readings not ruled**: (a) the founding flow's history parameter (sim plan §5.1) is where a
  life's start span is set; (b) Eponym's willingness rule (can I do it, would I risk that for
  you, is it more than I would bear; `willing.rs`) is the act score of ruling 95 with the
  asker's standing as a term, so asks need no sim rule of their own; (c) "dev intents: none",
  the crossing fixture's body presets being receipts and not play; (d) going to a new world is
  how a line ends, so no separate answer lets the line end. Rulings 95, 234, 238. From:
  `archive_docs/2026-10-28/2026-09-25_eponym_overlay_plan.md:102`, `:155`, `:160`, `:423`.
- **The session bin's name** (`crates/eponym-client/src/bin/session.rs`) is "a naming round, not
  a session default" (doctrine, Naming 3). From:
  `archive_docs/2026-10-28/2026-09-25_eponym_overlay_plan.md:469`.
- **Player experience** (charter proposal, "awaiting play and further discussion"): camera,
  control details, progression rates and world-generation coverage remain open. Begin the camera
  comparison with trailing third person and adjustable distance; test a second body shape before
  treating a humanoid skeleton as universal; death severity and recovery assistance
  configurable. Rulings 187, 382. From:
  `archive_docs/2026-10-28/2026-07-30_paredros_founding_plan.md:243-270`.
- **Sheet attributes**: candidates are force, coordination, endurance, sensory acuity, attention
  and memory; "This list and its scales remain open." From:
  `archive_docs/2026-10-28/2026-07-30_paredros_founding_plan.md:383-392`.
- **Learning currency and rates**: "Exact learning currency and rates remain open; do not
  implement universal XP or usage grinding as an accidental default. Repeated identical safe
  actions must have bounded learning value." Rulings 96, 141 to 143. From:
  `archive_docs/2026-10-28/2026-07-30_paredros_founding_plan.md:416-433`.
- **Worldgen reuse**: whether Eponym reuses the VTT's typed worldgen or grows its own is
  "deliberately undecided" and falls out of the world-noun profile extraction. From:
  `archive_docs/2026-10-28/2026-07-30_paredros_founding_plan.md:564`.
- **The word "borg"**: clearance is the wing founding record's open question 3; "Existing
  critter/borg/character vocabulary remains a historical convention under discussion." Ruling
  200. From: `archive_docs/2026-10-28/2026-07-30_paredros_founding_plan.md:237`, `:511-514`.
- **The charter against later rulings.** The charter says "lack of allies must never end the
  world"; ruling 238 lets the player go to a new world, which is how a line ends. The charter's
  "single-player first, real-time co-op parked" is overridden by 242 (two peers in E4), and its
  own note says its done-conditions are not authoritative until it is rewritten. The old plan
  names the fix as a charter rewrite or retirement. Rulings 238, 242. From:
  `archive_docs/2026-10-28/2026-07-30_paredros_founding_plan.md:11-17`, `:601`.

## Findings

- **2026-12-24.** The [game adapter](../crates/eponym-play/src/contract.rs) lowers asks and agreement acts with four numeric keys. An ask outside an agreement calls `Consider`, which records a reply. A journal preview must not use it. An ask under one calls `Exercise`. The [vocabulary](../crates/eponym-play/src/vocabulary.rs) weights a performed deed at +2 trust, +1 affinity. [Founding](../crates/eponym-play/src/founding.rs) supplies empty goal directives in the process builder. The [table's goal hooks](../../crates/isocosm-native/src/native/hooks.rs) filter visible events but retain goal text. They are neither an Eponym journal nor a safe way to expose a private reason.

- **2026-12-24.** [Sortie tests](../crates/eponym-sortie/tests/sortie.rs) already ask whether a deed explains a later answer. [Projects](../../shared/cosmograph/src/projects/mod.rs) track reserved and installed inputs. The new connection from a lost room use to a choice of remedy and a later demand is proposed.

- **2026-12-20.** `eponym-play/src/combat/precision.rs` intersects visible parts, but `contract/mode/actions/combat.rs::injury` sees only total harm and severed IDs. Ordinary harm can call `shared/cosmograph/src/harm.rs::wound` without a part; any sever suppresses the generic branch. `eponym-motion/src/solver.rs` constructs `BodyWorld` inside movement and inspects 7 × 9 × 7 cells. These are source findings.

- 2026-10-28: `eponym/crates/` holds `eponym-client`, `eponym-motion`, `eponym-play` and
  `eponym-sortie`; `eponym-world`, `eponym-social` and `eponym-identity` are gone, so the
  archived plan's module counts for them describe finished inventory. No Rust file under
  `eponym/crates` exceeds 600 lines. The per-family E2 closeout against its done-condition is
  still unrecorded.
- 2026-10-28: `shared/cosmograph-overlay/src/eponym/` exists (act, actuation, agree, ask,
  checkpoint, handoff). Native `shared/cosmograph/src/social/`, `knowing.rs` (771) and `reach.rs`
  exist, which probably covers the epistemic layer the families plan called unbuilt; confirm in
  E3.2.
- 2026-10-28: `StateDiverged` is still raised in `eponym-play/src/session.rs` (E3.6).
  `eponym_client::equipment_store` still has no caller beyond its `pub mod` in
  `crates/eponym-client/src/lib.rs`. The session bin is still `session.rs` under
  `crates/eponym-client/src/bin/`.
- 2026-10-28: the archived plan's status ("E3's phases below are next") and the later
  2026-10-17 statements that F3/F4 gates qualified conflict with the E3.7 record of source
  "uncompiled and untested under 826"; E3.7 stays open until a person reconciles them.
- 2026-10-28: the charter's phases P0 to P5 were superseded 2026-08-07 by the overlay plan's
  E phases; the charter still uses "Paredros" (Eponym's former name), "borg" and "character" as
  live vocabulary, against case 200. Arrived-outsider reserve accounting and body overlap in
  movement were carried from this plan to `sim` and `bodies`.

## Progress

- **2026-12-24.** Recorded 1443 to 1445. Connected the journal to everyday choice, amended the deferred terms entry and separated following a lead from assuming a duty.

- **2026-12-24.** Applied case 1440 to E3.2. The wider agreement vocabulary and E4 acceptance remain open.

- **2026-12-20.** B4. [Native release](../crates/eponym-play/src/contract/mode/actions/combat.rs)
  reads resolved hits in strike order. The body's living cell count at release
  supplies the existing conversion. Each hit can take only the named part's
  remaining cells. Severing spends the remaining cells once; subsequent hits
  on that detached subtree require no second payment. Supply one debit
  selection list per payable wound, in order. A bad payment rolls the volley
  back. A fall lacks a located strike and keeps the native draw. This does not
  qualify both clients or replace standalone vigour.

- 2026-12-20: D2 simplifies B4 to the existing hit and wound contracts. No new numeric law was chosen.

- 2026-10-28: cut from the Eponym overlay plan, the Paredros founding plan and DOC_README's
  open items.

- **2026-12-20.** B4/J2 distinguish contact identity from strike policy and specify both player and autonomous consequences. Runtime open.
