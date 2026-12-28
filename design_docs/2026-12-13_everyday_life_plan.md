# Everyday lives: what an act means, and why do it again?

**Status · 2026-12-28:** Cases 1524 and 1525 distinguish valuing a custom and teaching successors from knowing how the work is done. The mechanism is proposed.

**Status · 2026-12-24:** Cases 1444 and 1445 govern what agreements mean and how requests circulate. The mechanism below is proposed; Eponym's journal is case 1443.

**Status · 2026-12-20:** The evidence and local transaction obligations below apply to the open daily-life loops. D1–D10 still govern.

**Status (2026-12-13):** design, cases 1343–1352. Cosmograph owns the
common mechanism. Isocosm and Soothsayer supply their own practices,
occupations and play. The [wing record](2026-09-18_wing_design_plan.md)
keeps Mark's words. The mechanisms below are proposals. It is not a
second event log, a new edition, or an installed generator.

## The difference one condition makes

In the current Mill Ford world, Ada Wren asks Fen Ashby to mill. Fen
accepts grade 1 and refuses grade 2. Change the asker and keep the grade:
at zero danger the same contrast holds. Fen has grade 1. Nothing in that
refusal establishes an unwilling disposition. Neither answer has made flour.

A compact, illustrative reading of one native result:

```text
ask        Ada → Fen     work=milling     requires grade≥2     danger=0
answer     Fen → Ada     refused          evidence: held=1, margin=−1
agreement  unchanged     work performance absent from this exchange
unknown    whether Fen wants to learn, whether Ada read the refusal as a slight
```

These tokens bind roles and changes. The asker becomes the addressee of
the answer. The requested milling is **inside** the request; extracting
every verb as an accomplished fact would invent an act. Try the following
changes individually. Only the first three rows describe tested native
behaviour. Additional rows specify proposed readings.

| Change to the evidence | Reading supported | What would be a mistake |
|---|---|---|
| Lower the demanded grade to 1 | Fen accepts the request | Mark the work done |
| Form an agreement instead of asking for an answer | A commitment exists | Credit a delivery |
| Exercise that agreement successfully | A performance is recorded | Assert a quantity of flour without production evidence |
| Fen watches Ada demonstrate a technique | A demonstration occurred | Assume Fen learned it |
| Fen gains a skill after practising | Skill increased | Attribute that gain to Ada from timing alone |
| A supported learning event links the gain to the demonstration | Ada taught Fen that technique; Fen learned it from Ada | Count both descriptions as two gains |
| A bystander hears of the refusal but not the grade | The bystander can wonder why | Reveal Fen's skill or certify hostility |

## From a vocabulary to interactions

**Reading, not ruled.** Build the index in both directions. Given an
outcome, which processes could cause it? Given a particular act, which
meanings are warranted by what it actually changed?

- At load, index `rules::Process` by the effects it can produce, roles it
  can bind, required queries, costs, possible branches and rule edition.
  This is a list of possible means. Keep conditional and risk paths distinct.
  Give an authored process a vocabulary binding only where its effects do
  not suffice to pick out a purpose, role or convention.
- At resolution, read the accepted path and before/after facts at the
  same revision. Preserve source evidence for consequential changes:
  event, phase, effect address, bound entities, changed relation or
  account, quantity, agreement and authority. A declaration, unchosen
  branch, zero change or rejected attempt cannot supply a positive delta.
  A refusal can itself be an accepted speech act.
- Join evidence into a **frame**: a typed pattern of participating roles,
  changes and context. A single frame can depend on several events; one
  event can support several frames. Keep the evidence IDs and missing or
  conflicting requirements. Separate actor, affected person, object,
  beneficiary and witness. A missing role stays unbound.
- Query from a particular observer's knowledge *before* proposing meanings.
  Separate checked change, attributed statement, interpretation and unknown.
  An observed action need not disclose the intention it serves. A claim
  can change someone's next action without changing the original event.

### Which tokens belong together?

An index over all current `EffectKind` variants, for investigation rather
than another evaluator. Families below are descriptions, not Rust types.

| Inspect | Native kinds | Additional evidence to ask for |
|---|---|---|
| Resources | Transfer, Transform, Sunlight, Spend, Convert, Eat | What actually moved or changed kind? What funded it? |
| Relations, knowledge, skill | Relate, Trait, Practice, Note, Tell, Record, Ease | Which direction, whose account, actual gain, who heard? |
| Space and environment | Condition, Move, MovePaced, Step, Terrain, DirectOverflow | Was it a departure, arrival or field change? |
| Body and life | Birth, Bear, Bud, Death, Wound, Rot, Grow, Allocate, Carry, Heal, Graft, Regrow, Extend | Which part, which store, which capability changed? |
| Collective work | FoundPolity, ReserveProject, WorkProject, ProjectDecision, InstitutionDecision, Institution | Whose authority, whose stock, what was decided versus delivered? |
| Evaluation | When, Keep | Which path ran, which temporary value did it read? These are not social verbs. |

The social, knowing, custody and goal commands also contribute evidence.
`EffectKind::Carry` routes material within a body, not an item to another
person. `Keep` saves a calculation, not possession. Inspect the commands
and their accepted results rather than matching the spelling of a token.

### A representative catalogue

Cover contrasts rather than trying to handwrite all combinations of
people and objects. For each family maintain a positive case, its closest
alternative, a missing condition, an observer missing that condition, and
a reversal or later correction. Add a new distinction when it changes what
one can do, know, ask for or owe.

| Common observation | Deciding evidence | Supported readings |
|---|---|---|
| An object changes hands | Custody, authority, permission, due return, consideration, change of title | Hand over, lend/borrow, entrust, give/receive, sell/buy, return |
| A person occupies a dwelling | Site, continuing agreement, occupancy right, travel | Visit, reside, become a tenant, relinquish tenancy, depart |
| A thing works again | Prior loss of function, original identity, replacement, restoring act | Repair, replace, recover |
| One person acts in another's place | Existing duty, release, requested substitute, consent | Help, cover, delegate, take over |
| A valuable changes an account | Entitlement, past debt, amount credited, agreed discharge | Pay, repay, donate, refund |
| An utterance concerns an act | Speaker, addressee, tense, evidence, authority, uptake | Ask, offer, accept, promise, report, correct |
| A promised occasion passes | Deadline, performance, release, what was possible and known | Keep, miss, renegotiate; betrayal remains an interpretation |
| Someone gains access to information | Observation, source, confidence, audience, onward disclosure | Find out, confide, repeat, reveal |
| Work or skill changes | Demonstration, practice, prerequisite, attributable gain | Show, try, teach, learn |
| A practice persists | Repeat choice, available alternatives, cost willingly borne, beneficiaries | Habit, constraint, vocation or duty as competing explanations |

For the garden key: temporary authorized use with an obligation to give
it back supports **lend** from one role and **borrow** from another.
Safekeeping can transfer custody but deny use. A later return must satisfy
the right earlier obligation. A key can open the gate without entitling
its holder to enter. A one-off favour need not create a future duty.

### Classification, roots and inference

Use a subject index to *find* related patterns. Borrow the compositional
idea from [UDC's structure and tables](https://udcc.org/index.php/site/page?view=about_structure):
a subject with separate facets for participants, setting, material, time
and relations. A milling lesson belongs under both production and learning.
Those are search paths, not two events or actual UDC codes.
[VerbNet](https://verbs.colorado.edu/verbnet/) provides a useful comparison
for roles and subevents. [WordNet](https://wordnet.princeton.edu/) relates
senses and word forms. None supplies the world's physical or social laws.

Proposed language records, independent of the English rendering:

- **Root:** tongue, stable local ID, form, known pattern or salient aspect,
  first supported use and lineage of transmission.
- **Sense:** root or compound, perspective, role bindings, distinguishing
  evidence, community and period of use, earlier sense if extended.
- **Use:** speaker, hearer, occasion, form, intended reference if known,
  hearer's reading and evidence. A speaker can coin something a hearer
  misunderstands. A private coinage is not immediately a dialect.
- **Gloss:** language, source edition, external sense ID and mapping
  quality. A gloss can be approximate or absent. Preserve native IDs even
  if a browser pack uses compact row offsets.

Illustrative invented forms: `sel` means use, `va` back, `ren` another's
care. Ferry workers say `sel-va` of a tool that must be returned. Gardeners
say `ren-sel` of use granted in trust. After workers start using the first
compound of shifts they exchange, hearers may apply it to covering a
shift. The older sense survives. Check use and uptake among actual speakers;
isolation can preserve one meaning and contact can carry another (Processes
14). The English gloss for a loan can be OEWN 2025 `oewn-02329178-v`
(lend) or `oewn-02329022-v` (borrow). Neither ID is an ancestor of a root.

An inference proposal names the observer, candidate pattern, supporting
and contrary observations, unresolved roles and a possible distinguishing
question. Compare “Fen lacks the skill” and “Fen refuses to help Ada”.
Knowing the grade can settle the native refusal test. It cannot resolve
everything Fen privately feels. Reject citations outside the observer's
knowledge. Retain disagreement or abstain. If an interpretation affects
play, record the admitted belief with its source; replay does not rerun
a model. Only checked acts change custody, rights, skills or recorded work.

## How an ambition becomes an action

**Reading, not ruled.** Run the same patterns forward for understanding
and backward for planning. The person can use only patterns they know,
including things heard rather than performed. A story can suggest a way
to live without conferring the ability to live that way.

| What Fen would count as success | How to distinguish it | A step available now |
|---|---|---|
| This grain is milled | A delivery by Ada suffices | Ask Ada to take the work |
| I can do the work myself | The same delivery leaves the wish intact | Ask for a lesson or seek a way to practise |
| The community can cope without me | One delivery is insufficient; another willing worker must be available | Find out who else can cover |
| Someone trusts me with the mill | Mere skill does not settle the relationship | Seek a smaller responsibility and keep it |

These are hypotheses, not biographies assigned to the founders.

1. **Notice.** Reconsider a pursuit on a relevant change: a recurring
   shortfall, a chance encounter, a new example, a loss, an invitation,
   success worth repeating, a deadline. Include what the person enjoyed
   doing when nobody needed it. A craft is a possible means, not a motive.
2. **Imagine.** Bind the known effect to new participants or change what
   must last. Replace a one-time outcome with reliable access, doing with
   teaching, dependence with being able to do it oneself, receiving with
   reciprocating. Preserve the source of each component. A familiar model
   of shared work plus an example of instruction can suggest a teaching
   mill even if nobody has seen one. Do not conjure its recipe or funding.
3. **Identify the stake.** Represent a wish by holder, desired condition,
   beneficiary, horizon, protected conditions, known models and evidence
   of why it matters. Ask whether a substitute would satisfy it. If
   several wishes fit, leave them live. One observed choice is weak
   evidence for an enduring trait when every other route was closed.
4. **Find means.** Work back from the desired change to known processes,
   then their unmet prerequisites. Bind roles to real possibilities.
   A missing skill can suggest practice; a missing teacher suggests an
   inquiry. End a plan at another person's unmade choice. Mark cycles,
   uncertain assumptions and missing knowledge. Do not equate failure
   to find a route with proof that the wish is impossible.
5. **Choose today.** Case 1006 applies to available acts: need × trust
   that this means can deliver the effect × approval of the means and
   outcome. Derive need for a prerequisite from an actual blocked purpose.
   Credit its marginal help once, not once per path that mentions it.
   Compare with rest, ordinary routines and existing obligations. Trust
   in a technique differs from trust in a neighbour. A person can believe
   an act will work and disapprove of doing it. The simulation resolves
   the act against current facts; expectation cannot manufacture consent.
6. **Commit.** A wish by itself makes no goal note. A private resolution
   counts when it changes conduct: Fen protects a morning for study and
   forgoes paid cover. Bind adoption to an accepted event, with a fresh
   goal ID. A failed external request can still be an attempt on behalf
   of a goal if a genuine request event exists. Never backdate adoption
   through earlier acts or infer a private resolution from a score alone.
7. **Learn.** Compare predicted and actual effects separately from how
   the person regards them. Repeated voluntary trade-offs or a formative
   event can support a trait. A protective habit can affect attention,
   preferred means, how long to persevere and what counts as a cost.
   Temperament biases these readings; it cannot bind a profession.
   A familiar observer might learn “Fen takes small jobs seriously but
   turns down work they haven't practised.” Show the known exceptions and
   revise the portrait when better evidence arrives.

**Valuing a custom (1524).** [L6](2026-12-28_composition_and_behavior_plan.md#l6-how-a-group-keeps-a-practice)
distinguishes the expected response, personal approval and willingness
to act on it. Valuing a method can make preserving it a purpose. A person
can object to a successful handoff, teach a different method or take on a
novice at a cost to today's work (1525). Preserve whose example reached
whom. A frequent practice is not an agreement. A correction leaves the
recipient a choice.

### From a purpose to a request

**Cases 1444 and 1445.** Requests can go directly to a person, pass by
word of mouth or be made publicly through people and institutions. Their
terms can differ. An agreement says what counts and who judges. The result,
payment and personal satisfaction can disagree. [Eponym's journal](../eponym/design_docs/2026-10-28_eponym_overlay_plan.md#quests-in-the-journal)
reads what reached one character (1443). The table's GM hooks are a different
reading of the same world.

**Reading, not ruled.** Extend the existing decisions, notes, relations and
agreements. The durable facts are what people did, learned, offered and
undertook. A quest is a player's way into that history. One situation can
support opposing goals, several requests and many accounts. A goal may
remain private. A discovery need not have a sponsor.

**Where the current machinery stops.** The [chooser](../shared/cosmograph/src/directing/choice.rs)
scores available processes for deliberative actors. [Mill Ford](../shared/cosmograph/src/quickstart.rs)
uses normative arrivals. Neither a craft grade nor the existence of the chooser
generates the ambitions above. The [directives](../shared/cosmograph/src/goals/directives.rs)
bind explicit goal keys to accepted acts. To have many people independently
seek the same kind of work, bind fresh occurrences at commitment, not one
literal key per process. Derive a goal's thread from the record as now.
Give its holder a test for success and a way to reconsider a blocked means;
do not infer either from the goal's display text.

**When does anyone ask?** Reconsider a purpose on changes to its known
means, beneficiaries, risks or time limits. Work backward from a desired
result to missing conditions using the [same model as everyday choice](#how-an-ambition-becomes-an-action).
For each gap compare doing the work, learning, acquiring the result, asking,
organizing, waiting, changing the means or leaving it undone. Consider who
can be reached and trusted, the cost of disclosing the need, their competence
and likely terms, what the asker can afford or credibly promise, and other
claims on both parties. Use the actor's evidence and ordinary choice score.
Stop at another person's unmade choice. The recipient weighs a request against
their own purposes. A player is one possible recipient, never a required one.

| Origin | What can change the choice | What an undertaking could actually require |
| --- | --- | --- |
| Livelihood, care and repair | Loss of shelter, caregiver, harvest, [room use](../mesocosm/design_docs/2026-10-28_sim_plan.md#rooms-and-facilities) or access | Restore a use, deliver a quantity to someone, keep a service available through an interval |
| Ambition, teaching and succession | A new example, a missing skill, a departure, an office becoming vacant | Arrange instruction, demonstrate a capability, find someone willing and eligible to take responsibility |
| Discovery, testimony and conflict | An uncertain route, disputed claim, loss of contact, contradictory evidence | Obtain an account, check a passage, bring evidence to a judge, establish contact; a finding can be negative |
| Shared dangers and public works | Predation, changing water, displacement, interrupted trade or a contested resource | Protect people in transit, supply a settlement, restore a crossing, negotiate access subject to actual authority |
| Social ties, custom and redress | A broken promise, injury, gratitude, rivalry, obligation to kin or a practice worth preserving | Return property, make restitution, secure consent, perform a service or convene people. Forgiveness is a separate judgment. |

These are combinations of roles, known processes and conditions, not a
closed list of quest types. An inaccessible crossing can motivate repair,
a ferry, relocation or opposition to reopening it. None needs a selected
plot. A refusal or an unexpected cost becomes evidence for later decisions,
not an automatic next task.

#### Proposed records and boundaries

| Existing home | Additional information needed |
| --- | --- |
| Cosmograph choice and goals | A purpose names the desired condition, beneficiary, time horizon, protected conditions and evidence. On actual commitment link a fresh goal to the accepted act. Index bindings by subject, site, required capability and due time. A wish alone stays a candidate. |
| Social offers | Give an issued request an identity and revision, issuer and authority, beneficiaries, disclosed need, audience, terms offered, availability and any limit or expiry. Link related offers without exposing a private motive. A draft or preview makes no deed. |
| Knowing and telling | A delivery or report names what was actually conveyed, source chain, speaker, hearer, time and offer revision if known. Preserve contested accounts. A report can be useful without granting authority to change terms. |
| Social agreements | Bind the accepted version to named parties and roles, performance clauses, judge, consideration, outstanding quantities and later amendments. Reuse agreement identity and history. One agreement may serve multiple goals and one goal may depend on several agreements. |
| Native acts, projects and ownership | Cite actual events, measured changes, authors, recipients, custody, reservations, transfers and costs. Distinguish the cause of an act, the goals it knowingly served and beneficiaries who gained incidentally. |
| Judgments and settlement | Record a finding with clause, authority, evidence available to that judge, time and reasons. Link what became due, what actually changed hands and any contest, correction, release or remaining claim. Do not rewrite the event being judged. |

**A shared problem is not a shared motive.** Suppose the workshop loses
its enclosure. The owner wants to resume production, a resident wants the
street safe, a carpenter wants wages and a neighbour disputes the owner's
right to build there. A barrier can satisfy safety without restoring the
workshop. Renting another shop can restore production without satisfying
a promise to repair this one. The same repair can serve several purposes
without settling the boundary dispute. Each answer follows from what the
people required and learned. Group the visible consequences by their real
connections, not by giving everyone one quest ID.

**Branching follows the state of play.** For each plausible means identify
the unsatisfied requirement, the change that would meet it, who can make
that change and on whose terms. Stop planning across a missing fact or
another person's choice. Either can generate a request for information or
cooperation. Wake only dependent plans when the fact, choice or deadline
changes. Detect repeated requirements in a search path. Reuse a standing
request for the same need and remaining amount instead of asking again
each tick; a new beneficiary, changed terms or a recurring loss can warrant
a new offer. Resolving the need invalidates dependent suggestions but does
not silently cancel contracts or erase what someone already spent.

**How people hear.** A direct ask needs a real encounter or communication
path. A referral conveys someone's version. A public call comes from a
person or an authorized institution and reaches those who encounter or
hear about it. Reuse reach for broad circulation and held notes for private
terms. A rumour may be late, mistaken or deliberately misleading. Knowing
a tavern story is not knowing the issuer's private resolution. Repeated
reports from one source are not independent corroboration. A changed or
withdrawn call stops new commitments under the old terms; an uninformed
traveller can still set out. A binding offer made earlier stands or changes
by its own terms.

An observer's standing toward another must use evidence available to the
observer. Record the act once, project its known or reported interpretation
per observer and reconsider affected choices after a correction. Test for
leaks in verdicts as well as wording: a secret deed cannot silently alter
a stranger's willingness before a report reaches them.

**Who may act.** Distinguish an invitation to negotiate, a request with
limited places, a standing arrangement and an offer payable for a qualifying
result. Let terms express whether several participants may cooperate or
compete, how much remains and how credit is shared. At acceptance recheck
the issuer's authority, parties, version, remaining capacity and any promised
reservation against the same revision. Serialize competing acceptances.
Learning about the last place does not reserve it. A sponsor without funds
can make a promise where the terms allow credit; a promised payment is not a
transfer. Report conflicts without disclosing unrelated private commitments.

#### What counts as performance

A clause describes the required **result, act or service**, subject or
recipient, place, quantity or duration, allowed substitutions or performers,
deadline if any, required evidence and who may decide. Use the world's
admitted measurements and actions rather than comparing prose. A promise to
restore access can allow a different route. A promise to rebuild a particular
bridge cannot be met by pointing to a ferry. For service over time keep the
covered intervals and gaps, not merely the last observed state.

Keep these answers independent:

1. **What happened?** The world records actual acts and resulting conditions.
   Match at the time required. Preserve proof of past delivery even after
   consumption. A later collapse need not undo a one-time repair.
2. **Whose work counted?** Apply the clause to contributions, permitted
   substitutes and timing. Someone can restore a condition without accepting
   a job or knowing whose purpose they served. Do not record retroactive
   participation. Use a disclosed undertaking rather than exposing a private
   parent goal just to satisfy the native adoption-knowledge check.
3. **Who judged it, on what evidence?** A directly measurable term can use
   its admitted test. If a person, office or group decides, use its authority
   and available evidence. Preserve the difference between unknown, disputed
   and rejected. A mistaken or dishonest ruling can have real consequences.
4. **What remains due?** Charge a given contribution or transfer once under
   its terms. Track partial work, competing claims, inability to pay, breach
   and redress. A deed saying “performed” and an agreement ended as “work
   done” establish neither production nor payment. Keep trust and later
   judgment tied to the observer's evidence, including corrections.

Use ordinary time and local updates. Recheck affected clauses when their
inputs change or a term comes due. Keep named commitments, reservations,
credited work, relevant witnesses and outstanding claims across changes of
detail. Protect necessary evidence under Record 2. A successor can take on
a responsibility through a new act; a dead holder cannot end a goal.
Translate neither a changed camera nor opening a journal into elapsed work.
On reload derive the same answers from the authoritative records. Avoid a
full walk of all goal notes, a copy of the entire retained event set per
new adoption or a world clone per message. Preserve exact same-tick ordering
and the existing refusal of participation before adoption when replacing
those costs.

**Done when** the same conditions with different aims, means or knowledge
can yield self-help, an ask, a counteroffer or deliberate inaction. Vary
only the judge or promised result while holding the work fixed. Show a
public call with two competing acceptances, an old report after withdrawal,
a private motive behind public work, an unobserved deed, an incorrect
accusation later corrected, partial delivery, acceptance without payment
and payment without satisfaction. Compare watched, unattended and reloaded
outcomes, including a dead party and duplicate submissions. Check that a
fabricated completion label creates neither output nor earned credit, and
that irrelevant sleeping settlements add no work to a local decision.

### Nell and the lease: four records, two clocks of knowledge

A landlord lets a shop to someone else. At once, signing that lease is
no longer feasible. Until Nell hears, she may still save for it. A
rejected application is different from a signed lease. When she learns,
she can wait, find another site or change the aim. Keep the same goal
if the success condition still holds as a target. If she changes from
owning a shop to keeping the neighbourhood served, link a successor goal
rather than rewriting what she used to want.

If she signs and loses her regulars, retain separately:

- the achieved condition and its witness;
- consequences, including costs and who bore them, with their own evidence;
- Nell's dated judgments, which can disagree over time;
- later conduct, including compensating, revising or handing work on.

A blocked route, a pause, success at a cost, an inherited responsibility,
a mistaken belief in success and a change of heart are distinguishable
without making each a terminal enum value. Whether the native ending wire
type changes is open. Keep old saves honest. A successor must accept a
responsibility; one person's change of heart cannot adopt another's goal.

## Integration and done-conditions

- **Cosmograph.** Use the same action and evidence rules for backstory,
  ordinary play and return visits. Read from the decision's snapshot,
  recheck at resolution, keep goal participation separate from immediate
  cause, and preserve simulation replay. Index affected roles, resources
  and due occasions instead of recomputing every life per tick. No second
  scheduler for the booth. Respect aggregate histories (World 10).
- **Isocosm.** A known act can become a hook. Filter motive and wording
  separately: observing someone save must not reveal a secret lease plan.
  Show different defensible readings to two observers, then let one learn
  why without informing the other. Test read-only inspection and replay.
- **Soothsayer.** Show the actual choice, ask for a stance and respond to
  the performance. Advice may change the listener's belief about a route;
  they still choose. Each world supplies its own culture and calendar.
  A guest copy carries selected evidence with local IDs and source
  provenance. Do not resolve omitted people, rights or live promises
  against coincident IDs. The original remains independent. The consumer
  record is `cleromancy/design_docs/2026-11-11_fortune_teller_plan.md`.
- **Custom.** Hold the useful effect constant. Vary who is watching,
  the actor's regard for the practice and the price of objecting.
  Separate an objection from compliance and training from authority.
  End the original request and check whether the learner now invites
  and trains a successor without being asked.
- **Discriminating checks.** Vary only grade, only motive, only observer
  knowledge, then only the local word. A translated word must not change
  an outcome. A different stake should sometimes select a different act.
  A forced act must not by itself teach a preference. Withhold evidence
  of a lost opportunity and verify that the world blocks the impossible
  result while permitting an honest mistake. Check a stale reason, a
  corrected account, duplicate delivery and a disclosure by inference.

### When someone is actually being managed

[Population D14](2026-12-14_cosmograph_simplification_plan.md#what-to-preserve-and-who-acts)
rules out using an occupation list as an engine for all life. Keep distinct
the ability to perform an act, an opportunity to perform it now, a player's
preference, a commitment someone actually made and the work they completed.
For example, holding the mill lease permits access; it does not teach milling.
An experienced miller may still have neither permission nor power for the wheel.
A stopped wheel does not cost them their skill.

**Reading, not ruled: the management control.** Where a player has management
rights, derive the available kinds of work from actual processes in this
world. Let the player compare multiple people doing one kind of work and
multiple kinds of work available to one person. Keep the person's identity
on each commitment. Show skill, availability, current commitment, effective
priority and the first blocking reason the seat can know. Distinguish
incapable, forbidden, temporarily blocked, disabled by preference, already
busy and unwilling. Never imply that turning a preference up overcomes a
missing hand or a refusal. Hide undisclosed reasons without inventing one.

**Authority (1400–1401).** A player may suggest a priority for a member or
a subclade. It describes what to pursue when possible, not an instruction
to execute a task. A subclade preference does not give every member the
same ability or knowledge. Rank alternatives in each member's perceived
situation. A hungry, injured or occupied member can depart from the
preference. The player can inspect why within what their seat can know.
An accepted commitment is a separate event with its own terms.

**Reading, not ruled.** Save the subject or subclade, permitted scope,
kind of opportunity, relative preference and revision. Show the source of
the applicable preference and any personal exception. Let the player
compare, reorder and clear it. Do not mutate the process definition or
create a task per member. Clearing advice removes its current influence;
it cannot unteach a habit, undo a deed or unmake a commitment. See
[the automatic chooser](../mesocosm/design_docs/2026-10-28_mesocosm_overlay_plan.md#learning-a-strategy-from-play).

[Delegation and changing roles](2026-12-28_composition_and_behavior_plan.md#l5-learning-a-role)
distinguish raising skill from learning when somebody else can cover.
A delegated member can change its own readiness without changing an
agreement. An expected replacement is not a transfer of responsibility.
For a managed subject, show willingness, an accepted handoff and actual
performance as distinct events.

For [rotation, shared practice and apprenticeship](2026-12-28_composition_and_behavior_plan.md#how-others-learn-to-cover)
keep the request apart from each participant's decision. Show relief
actually delivered, practice performed and ability to cover later as
different outcomes. The teacher can finish the work without the pupil
having done it. A joint attempt can teach both without doubling output.

**Done when** two people sharing a skill can have opposite priorities.
Change only one person, then only the shared preference. Check both the
effective order and what actually happened. Interrupt by loss of access,
refusal, injury and withdrawal of management rights. Reopen, resume or
reassign with a real transfer; check who was paid, who learned and who can
explain the choice. Repeat with an unplayed settlement and check that this
UI is not a prerequisite for its residents to act.

### Consequences, testimony and local work

**Retire the completion label as evidence of the work.** A proposal can
be declined. An accepted post can be held by someone incompetent. Work can
happen without payment, payment without work, and reputation without either.
Give the player access to those contradictions through play.

| Question | Durable distinction | Consequence |
|---|---|---|
| Who may do it? | Claim, authority, terms, interval, holder and actual access | Losing a lease does not teleport a tenant or move the grain. |
| What was done? | Performer, exercise, inputs, output, interruption, costs and recipient | An unattended completion reason alone cannot create goods, wages, practice or trust. |
| What did someone learn? | Witness, topic, evidence, time, source, channel and uncertainty | A report can contradict observation. Remember each account without rewriting the act. |
| What can they now do? | Belief adopted or doubted, skill demonstrated, debt, remedy, plan or refusal | Hearing an accusation can change tomorrow's hiring without changing yesterday's yield. |

Use the same distinctions at polity scale. Title, occupation, supply,
legitimacy and enforcement have different holders. A ruler's order to
deliver grain is neither universal knowledge nor proof of dispatch.
Represent an office separately from its current occupant. A vacancy, a
rival claimant, coercion or a blocked route can interrupt execution.
A story opportunity reads the resulting conditions. Introducing a new
event is a declared exercise of authority, not a retrospective change
to make a sentence true.

**Replace whole-simulation candidates for local facts.** In
`knowing/telling.rs` and `goals.rs` isolate the read set (speaker, hearer,
topic, evidence, relevant group links and applicable gates) and the
affected write set. Check their versions, disclosure and cost limits before
publishing changes together. Schedule only readers whose inputs changed.
Index expected absences too: a newly granted permission or first witness
must wake the right goal. On conflict re-evaluate against current facts
or refuse without partial testimony. Reuse a short-lived immutable root
for a large inquiry rather than copying all sleeping settlements.
Keep cause chains that justify outstanding obligations or legends; collect
transient details under Record 2. Trust is scoped to a topic and evidence,
not global popularity.

**Done when** two players with different disclosures see different defensible
accounts of the same disputed work. Revoke only the lease, then vary only
who witnessed it. Compare occupation, production, payment, later decisions
and available remedies through succession, save and return. Include a lie,
a retelling loop, a corrected source, a lost witness and an absent speaker.
A teller cannot multiply evidence by repeating the same origin. Scale
unrelated sleeping households independently of recipients. Show actual
records copied and readers visited. A fabricated completion label and a
full-world candidate both fail.

For the booth, use
`soothsayer/design_docs/2026-12-20_whole_reading_plan.md`. A reading may
give someone a new interpretation, not a lease, a past event or knowledge
they could not possess. Apply D2 to guest copies, not a two-way save link.

## Decisions

- **D1, everyday lives belong to cosmograph (2026-12-13), refines directing.7; promoted to case 1343.**

  Links: area Directing and play · draws on 1343 · summary Isocosm and Soothsayer use one account of everyday action with different settings and play.

- **D2, guests are copies by choice (2026-12-13), refines record.4; promoted to case 1344.**

  Links: area Record and history · draws on 1344 · summary A guest copy brings selected history into a separate world without a return channel.

- **D3, imagining a future (2026-12-13), refines schema.6; promoted to case 1345.**

  Links: area The sim's schema and saves · draws on 1345 · summary Experience supplies the parts of an ambition. Their combination can be unprecedented.

- **D4, a commitment changes conduct (2026-12-13), refines directing.7; promoted to case 1346.**

  Links: area Directing and play · draws on 1346 · summary The holder acts on the wish, even privately, for it to become a commitment.

- **D5, purpose outlasts a route (2026-12-13), refines directing.7; promoted to case 1347.**

  Links: area Directing and play · draws on 1347 · summary A blocked route calls for reconsideration. It does not dictate a goal ending.

- **D6, familiarity earns a portrait (2026-12-13), refines schema.6; promoted to case 1348.**

  Links: area The sim's schema and saves · draws on 1348 · summary Repeated choices and exceptions can support a description for a familiar observer.

- **D7, achievement, cost and judgment can part company (2026-12-13), refines directing.7; promoted to case 1349.**

  Links: area Directing and play · draws on 1349 · summary What happened, its costs, the person's changing appraisal and further acts stay distinct.

- **D8, a lost opportunity need not end an intention (2026-12-13), refines directing.7; promoted to case 1350.**

  Links: area Directing and play · draws on 1350 · summary The world changes the available means. The actor revises intentions on their own evidence.

- **D9, cultures make words from acts (2026-12-13), refines schema.7; promoted to case 1351.**

  Links: area The sim's schema and saves · draws on 1351 · summary Known acts ground local roots, compounds and semantic drift. English glosses remain separate.

- **D10, an interpretation belongs to an observer (2026-12-13), refines processes.11; promoted to case 1352.**

  Links: area Processes and rules · draws on 1352 · summary Inference offers evidenced alternatives for a person. Only checked effects establish what happened.

- **D11, performance and judgment (2026-12-24), new, Directing 9; promoted to case 1444.**

  Links: area Directing and play · draws on 1444 · summary Terms name what counts and who judges; payment, results and satisfaction may differ.

- **D12, circulation (2026-12-24), refines directing.9; promoted to case 1445.**

  Links: area Directing and play · draws on 1445 · summary Direct requests, word of mouth and public calls can carry different terms.

## Findings

- **2026-12-24.** [Goals](../shared/cosmograph/src/goals.rs) keep a set of retained event IDs at each adoption. The native link from a [staged process](../shared/cosmograph/src/stage/goals.rs) requires an individual event. [Offers and agreement endings](../shared/cosmograph/src/social/asks.rs) use the deed list for standing, without checking that the actor knows each contributing deed. Exercise records a deed and a history entry. The [stock project](../shared/cosmograph/src/projects/mod.rs) separately knows reserved inputs, progress and outputs. The [Mill Ford checks](archive_docs/receipts/2026-12-13_everyday_life_plan_receipts.md#2026-12-24) distinguish agreement actions from changes to production records. Establishing which work fulfilled a particular promise remains open.

- **2026-12-20.** `social/terms.rs` uses provisional caution; `knowing/statements.rs` distinguishes assertion sources. `knowing/telling.rs` and `goals.rs` can clone state while preparing changes. These are broader than the records a single communication necessarily changes; the actual bytes shared versus copied must be measured.

- 2026-12-13. [Mill Ford probes](archive_docs/receipts/2026-12-13_everyday_life_plan_receipts.md).
  The controlled milling refusals follow competence. Ending a tenancy
  need not change the resident site. `WorkDone` is an admitted explanation
  even with zero recorded exercises. The reason is not a production witness.
  An exact dictionary lookup of a native variant name cannot be the parser.
- 2026-12-13. Under `shared/cosmograph/src/`, `rules/mod.rs` declares
  process requirements, commitments, effects and risk. `rules/effect/kind.rs`
  classifies variants. `meaning/` resolves semantics. `schema::Event`
  identifies subject, optional object, process, cause, agreement, place
  and time; it does not by itself contain every resolved effect or motive.
- 2026-12-13. `quickstart.rs` founds Mill Ford with `Method::Normative`,
  supplying only caution in the five-slot disposition. `social/terms.rs`
  labels that axis assignment provisional. `directing/choice.rs::deliberate`
  selects among choice processes for `Deliberative` actors. The two
  methods are not interchangeable. `arrival.rs` initializes empty tenets;
  `schema::Tenet` stores fields, not an ambition generator.
- 2026-12-13. `goals.rs` admits explicit adoption, participation and
  ending (Met or Abandoned). Only the holder can end a goal. Another
  participant must know its adoption. `goals/directives.rs` also binds
  authored directives to a real accepted event. `crates/isocosm-native/src/native/hooks.rs`
  filters events and cause links by observer but keeps the adoption text.
  Do not put a private reason in that visible text.
- 2026-12-13. `soothsayer/scripts/wordnet.py` reads OEWN 2025 IDs but
  emits a compact graph using row positions. Add an edition-qualified
  mapping before referring to those rows from another build.

## Progress

- **2026-12-24.** Cases 1444 and 1445 connect purposes to direct asks, reports, public calls, agreement tests and judgments. Specified observer and settlement checks for Eponym's journal (1443).

- 2026-12-20: Applied the distinction between standing advice, a choice
  learned from play and an undertaking accepted by a particular member.

- 2026-12-20: Applied case 1398 to personal commitments and configurable
  work preferences. The proposed controls are separate from ordinary life.

- 2026-12-13. Design and vocabulary analysis recorded. Native goal and
  telling tests, controlled settlement runs and English lookup checked.
  Autonomous pursuit, inferred readings, language change and copying
  guests remain unimplemented.

- **2026-12-20.** Added the replacement for label-driven success and global work on local testimony. The existing Mill Ford counterexample is a required negative control.
