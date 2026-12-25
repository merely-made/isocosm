# Our games and the sim, next to games like them

Dec 23, 2026 · @Mark

Games that put you in a big living world keep most of it as cheap numbers and save the detailed simulation for what’s near you. Ours still runs one detailed engine over everything. On the cloud machine I used, a Mesocosm world of a thousand creatures managed about 4 steps a second, where it aims for 10.

The population solver you’ve been drafting is the right cure, and I’d take it further. Step it by the day, give every creature a real lifespan, cap how many groups a place can hold, and keep today’s engine for the few lives someone is actually following. That makes a living world affordable and leaves alone the parts that set yours apart.

## What games like this are

Each of these had to answer one question: how is a life stored when nobody is looking at it?

| Game | How a life is stored | What happens away from you | What you steer |
| --- | --- | --- | --- |
| [SimEarth](https://en.wikipedia.org/wiki/SimEarth) | One icon on a tile stands for a whole population | Everything is already a population | The planet’s rates |
| [SimLife](https://webarchive.ars.electronica.art/en/archives/festival_archive/festival_catalogs/festival_artikel.asp%3FiProjectID=8755.html) | Individuals with 46 genes on a small tile world | All of it runs, so the world stays small | The genes and the laws of physics |
| [SimAnt](https://en.wikipedia.org/wiki/SimAnt) | Individual ants | The colony follows its scent trails | One ant at a time, who recruits and lays trails |
| [Creatures](https://www.alanzucconi.com/2020/07/27/the-ai-of-creatures/) | A few animals, each with a simulated brain, chemistry and genome | Small enough to run whole | What they learn |
| [Dwarf Fortress](https://dwarffortresswiki.org/Extinction) | Individuals at your site, a head count for wildlife by region | Kills come off the head count, down to local extinction | A fort or one adventurer |
| [Thrive](https://www.revolutionarygamesstudio.com/devblog-26-learning-the-basics/) | Cells near you in full, each species as an average | [Populations are scored](https://community.revolutionarygamesstudio.com/t/auto-evo-algorithm/9065) between your generations | Your species’ body |
| [Rain World](https://gamedeveloper.com/design/crafting-the-complex-chaotic-ecosystem-of-i-rain-world-i-) | Every creature persists | They go on hunting, fighting over ground and finding shelter | One animal among them |
| [Veloren](https://gitlab.com/veloren/veloren/-/blob/master/rtsim/src/data/actor.rs) | About 13 fields per character | A character nobody is near thinks one tick in ten | One adventurer |
| [Victoria 3](https://admin-forum.paradoxplaza.com/forum/developer-diary/victoria-3-dev-diary-76-performance.1570277/) | Groups of like people with a count, from about 20,000 to 100,000 groups | Small groups merge, and growth runs once a month | A country |
| [Bellwright](https://80.lv/articles/how-bellwright-simulates-a-living-medieval-world-with-thousands-of-npcs) | More than a thousand villagers in full | All of them keep acting, wherever you are | One character, then a village |
| [Madingley](https://pmc.ncbi.nlm.nih.gov/articles/PMC3995663), a scientific model of life on Earth | About a thousand groups of similar animals per map cell | The most alike groups merge when there are too many | It’s research, so nothing |
| [Foundry](https://foundryvtt.com/api/index.html) | Characters, items and spells as records with [their rules attached](https://github.com/foundryvtt/pf2e/wiki/Quickstart-guide-for-rule-elements) | There is no living world behind the table | Your seat |

The ones that give you a body in a big world keep two forms of a life. In Dwarf Fortress, Thrive, Rain World and Veloren, a creature far away is a head count, an average or a few fields, and up close it’s a body and a mind. They think less often about whatever is out of sight: [RimWorld](https://docs.google.com/document/d/e/2PACX-1vRCjqVtPQDFGu4POiKTUd_8o3U2Asdhx99SOvcgU66ABdYtk3Cgndd53yJ6BC4tZX530pp_m6lf4Z9P/pub) can drop a creature you aren’t looking at from 60 updates a second to 4. And they save the world as it stands, with replays kept as a [separate feature](https://cf-www.factorio.com/blog/post/fff-270) where they exist at all.

Bellwright shows the other road is open, if each full character is cheap enough.

## What ours is

Cosmograph keeps accounts for nature. Every bite, birth and step is a checked transaction, matter moves between accounts and none is made or lost, and each act leaves a receipt saying what caused it. You can undo an act, branch a world and replay it exactly, and the rules of nature are data you can edit. I didn’t find a game that does all of that, and I’d keep it.

As a way to run a whole world it’s expensive, and most of what Mesocosm pays for isn’t the sim.

*Chart: The sim is under a third of each Mesocosm step (Mesocosm’s own timers, 170 steps of a new default world)*

+ The sim itself: 31% of a step
+ Hashing and checking the world: 29% of a step
+ Copying the world: 20% of a step
+ Everything else: 21% of a step

- **Speed.** A new Mesocosm world with about a thousand creatures averaged 4 steps a second over its first 200. At the pace I measured, a year of a starter world would take 16 to 34 hours.
- **Checking.** About seven times a step, Mesocosm writes its physical world out as text and hashes it, to be sure a paused choice still belongs to that world. Inside the sim, about two thirds of the time goes to looking things up by name and allocating memory.
- **Short lives.** A default creature starts dying of old age at one hour and is gone by about two. That’s left over from before a tick meant a minute, and you [ruled for real lifespans](https://github.com/merely-made/isocosm/blob/e7a87902ce7ad2c521bda2830f3471ae1a2c60d6/design_docs/2026-09-18_wing_design_plan.md?plain=1#L11988) on November 1. In three starter worlds run both ways, real lifespans made a minute of world time 9 to 16 times cheaper.
- **Grouping.** Creatures share a group only while they’re exactly alike, so 574 starting groups [became 16,431 after one step](https://github.com/merely-made/isocosm/blob/main/mesocosm/design_docs/2026-10-28_sim_execution_plan.md#progress).
- **Loading.** Opening a save replays it from the founding. An hour of world time took 4 to 11 seconds, and it grows from there.
- **Dying out.** Two of four varied starter worlds were empty within eight hours of world time. In three default worlds left to run for 15 to 20 hours, the second plant shrank each time and died out in one.

## What I’d change

You’ve already started on the main fix. The local draft of a population solver [steps 1.6 billion lives, held as 65,536 groups, in about 16 ms](https://github.com/merely-made/isocosm/blob/main/mesocosm/design_docs/2026-09-18_sim_prior_art_brief.md#inhabited-geography), and [last night’s plan](https://github.com/merely-made/isocosm/blob/main/mesocosm/design_docs/2026-10-28_sim_execution_plan.md#e6c-one-clock-and-one-commit) brings it into Cosmograph under one clock. That’s the shape the big-world games arrived at. Here is how I’d finish it.

*Diagram: Most lives are counted, and the few you meet are lived in full (One world, two forms of life)*

+ History before play · Populations alone, run for years
+ A fight at the table · The edition’s rules, by the round
+ Populations (highlighted) · your draft solver
  + Groups of similar creatures in each place:
  + how many, how old, how big, how well fed
  + and what they inherited
  + Moves by the day
  + Keeps totals: who ate whom each season
+ The cast · the engine you have
  + The life you play, its kin, and anyone met,
  + named, bonded with or put to work: a body,
  + a mind, wounds, moods and memory
  + Moves by the minute
  + Keeps a receipt for every act
+ One set of accounts: the same places, the same matter, the same lineages
+ History before play → Populations: sets the opening
+ The cast → A fight at the table: hands over bodies
+ A fight at the table → The cast: hands back results
+ Populations → The cast: draw out
+ The cast → Populations: fold back
+ Populations — One set of accounts: the same places, the same matter, the same lineages
+ The cast — One set of accounts: the same places, the same matter, the same lineages

1. **Step populations by the day.** A step of the draft has no length yet. At 16 ms each, a year costs about 6 seconds by the day and more than 2 hours by the minute. Acting on a place can still wake its groups early.
2. **Give every world real lifespans.** The draft refuses them, and so do nine of the rules written for nature. That’s cheapest to settle before the solver goes in. A world founded in the editor should also run by the same rules as one from the command line.
3. **Cap the groups in a place.** When there are too many, merge the two most alike and keep every unit of matter. The plan is careful about rare traits, and this protects them, because the odd ones are the last to merge.
4. **Keep today’s engine for the cast.** The life you play, its kin, and anyone met, named or put to work is drawn out of its group with its share of matter, then folded back once nothing sets it apart. With real lifespans, that engine can carry a thousand of them at play speed.
5. **Let the table borrow the cast.** An encounter asks who lives here, draws them out and hands them to the edition’s turns. Kill three wolves and the valley has three fewer.
6. **Save the world as it stands.** Keep the log beside it for causes, undo and settling disagreements between players. Check one against the other when you save, instead of seven times a step.

Keeping a web alive is still the open problem. The draft’s longest run lost 96 percent of its members. I tried a rough version of the first three changes: twelve kinds of plant and animal in 64 places ran for 60 years in about half a minute, with every unit of matter accounted for and 9, 12 and 12 kinds alive at the end on three seeds. It leaves out body plans, wounds and minds, so it only hints at the ecology. But something that fast is how you’d find one that lasts, because you could try a thousand worlds in an evening.

The real risk is the join. If the counted valley and the watched valley follow different rules, the place will change character when somebody walks in. Both forms have to read the same traits and the same bodies. The test is to draw a hundred wolves out, run them for a week, fold them back, and see whether the valley still reads the same.

## Where ours can be different

- **Encounters that are a census.** A random encounter table is a guess about who lives in a place. Yours can be the answer: who lives there, what they’ve been eating, and who’s left after the party comes through. Dwarf Fortress counts its wildlife this way. I found no tabletop with a living world behind it.
- **Descendants who play like you.** Dragon’s Dogma has one companion who [learns from how its owner moves and decides](https://news.capcomusa.com/lets/browse/dragons-dogma-pawns-learn-organically-as-you-play). Here the learning can run down a family, so a line you’ve played for ten generations hunts the way you hunted.
- **Bodies whose shape matters.** Spore let people build any creature, and [the shape changed nothing](https://www.designer-notes.com/spore-my-view-of-the-elephant/). Yours already works out speed, feeding and wounds from the parts.
- **A world that can say why.** Will Wright wanted players to [open the hood of the model](https://hci.stanford.edu/seminar/abstracts/95-96/960426-wright.html). Your receipts say what caused each act, and totals by season could say what happened to the deer.
- **Several seats in one world.** A GM, an adventurer, a creature and a whole lineage can share one place. Spore is the warning here too, because its team ended up making five games at once. Giving every seat the same verbs is what would keep yours from doing the same.

## Each game

### Isocosm

Nearest to it are Foundry for the table and Dwarf Fortress for the world behind the table. Right now it’s two tables in one window. The one it opens on already plays: you can paint ground, place tokens, roll initiative, open sheets and search the bestiary. The other is the living one. Mill Ford, the quick-start world, opened as a page of records with hashes, tick counts and a box for typing JSON. Its people are good, with Ada Wren milling under a tenancy with Brann Holt, but I couldn’t see them standing anywhere. The overmap asks for a party first, and the picture of the ground asks for a JSON file. The living side has a fight board too. I only reached it through a test bench from the command line, where it was a bare slab with two numbered discs.

Joining those two is the most valuable work I can see in Isocosm. Found a world, and its map is the board, with its people standing on it. Then spells. Of the 319 in the SRD, Fire Bolt, Shatter and Magic Weapon run as rules, and 52 can change the ground if the GM types the JSON. By a rough sort, about eight kinds of effect stored as data would cover 227 of them, and the other 92 are told at the table anyway. [Sigil](https://www.ttrpginsider.news/p/news-roundup-project-sigil-ends-development) is the caution. Wizards of the Coast launched that 3D table in March 2025 and cut its team in under two months, so looks alone won’t carry a table.

### Mesocosm

Nearest are SimAnt, Thrive and Niche. At its best it’s handsome, with long-legged green grazers on a hillside by the sea. Then it falls over. I left four new worlds alone, and in three of them the creature you play died 8, 22 and 42 world minutes in, which is a few seconds at full speed. The view went black and the pane offered 27, 140 and 202 heirs by number. The cause is the short lives again, because everyone in the opening cast is already an hour old.

[SimAnt](https://en.wikipedia.org/wiki/SimAnt) is the one to borrow from. You steer one ant, swap into another whenever you like, call others to follow, and lay scent trails the rest obey. That’s your real-time strategy idea with a body in it. [The Sims](https://gamesradar.com/games/the-sims/the-sims-design-mastermind-will-wright-says-the-first-sims-ever-made-were-too-good-at-staying-alive-and-needed-to-be-stupider-for-the-game-to-be-fun) is the other lesson. At first its people ran so well by themselves that almost anything the player did was worse. An animal left alone should get by, and one you guide should do better.

### Eponym

Nearest is Dragon’s Dogma, and I only read this one. The part worth protecting is already ruled: what you do by hand becomes what the character does alone, through a small set of techniques you choose to keep, write down or teach. That’s clearer than a companion who learns behind the scenes, because you can see what was learned. Whether it’s any fun can’t be judged until the driving and fighting are built.

### Mordial

Nearest are Patapon, Ratatan and NecroDancer, and I only read this one too. The timing window decides how it feels. NecroDancer’s makers [started with 20 percent leeway and ended up at 100](https://gamedeveloper.com/audio/game-design-deep-dive-finding-the-beat-in-i-crypt-of-the-necrodancer-i-), because demanding accuracy was only frustrating. The code here allows almost the whole beat, its tests use 20 and 2 milliseconds, and I found no default. Make it wide and let players narrow it.

Patapon’s [call and response](https://blog.playstation.com/?p=193468) fits you best: you play a phrase and the tribe answers. Here the answer can come from your descendants, who carry the phrase on. [Ratatan](https://en.wikipedia.org/wiki/Ratatan), by Patapon’s designer, is already a rhythm roguelike, so the descent is the part that’s yours.

## Rulings worth revising

These are the ones I found a good reason against. The first three matter most.

| What the record holds | The reason to revise it | What I’d hold instead |
| --- | --- | --- |
| [Processes 6](https://github.com/merely-made/isocosm/blob/main/design_docs/doctrine.md#processes-6-similitude-and-the-crowd): check populations against unattended individual runs, within 0.2 on each reading | The individual run isn’t a truth to check against, since two of the four varied worlds I ran died out by themselves. The plan also keeps any world that fails the check on the slow engine. You said it in November: “we need a baseline of normal from the sim, not exact simulation of the individual tier at the cohort tier.” Madingley was judged on whether its patterns agree with data and theory. | A population passes when matter is kept, its lines last across many seeds, and a disturbance moves things the right way. Compare with individuals only where a life is drawn out or folded back. |
| [Last night’s plan](https://github.com/merely-made/isocosm/blob/main/mesocosm/design_docs/2026-10-28_sim_execution_plan.md#e6c-one-clock-and-one-commit): a real contest settles every tick “until an equivalent calculation is established” | Food is contested almost everywhere, so most groups would step by the minute. At the draft’s own speed that’s over 2 hours for a year, against about 6 seconds by the day. Victoria 3 grows its populations once a month, and Madingley’s animals move and eat by the month too. | Populations step by the day. Minutes belong to the cast, and an act on a place wakes its groups early. |
| [Simplification plan](https://github.com/merely-made/isocosm/blob/main/design_docs/2026-12-14_cosmograph_simplification_plan.md#what-to-preserve-and-who-acts): let the work grow “with the number of consequential niches” | Differences multiply, and the plan sets no ceiling. In the engine as built, 574 groups became 16,431 in one step. Madingley holds about a thousand per map cell by merging the closest pair. | A cap for each place, as a setting. The odd ones are the last to merge, so a rare resistance survives. |
| [Schema 9](https://github.com/merely-made/isocosm/blob/main/design_docs/doctrine.md#schema-9-saves-stay-readable): every old save stays loadable, and loading replays from the founding | Loading slows down as you play. An hour of world time took 4 to 11 seconds to load. Veloren, Factorio and Paradox save the state. | Save the state, keep the log, and stop reading old formats until there’s a release to protect. |
| [Schema 10](https://github.com/merely-made/isocosm/blob/main/design_docs/doctrine.md#schema-10-new-rules-are-optional): a new rule is optional, and leaving it out keeps the old behaviour | Every rule becomes a switch, and the switches stop fitting together. Nine of them refuse real lifespans, and a world from the command line behaves unlike one founded in the editor. | A new rule is on once it works, and the old behaviour goes. |
| [Schema 8](https://github.com/merely-made/isocosm/blob/main/design_docs/doctrine.md#schema-8-one-rules-language-each-campaign-picks-who-leads): one rules language for nature and for editions | They’re different jobs. Nature wants a few fast formulas, and an edition wants hundreds of effects built from parts. Foundry’s 5e system gets by on [12 kinds of activity](https://github.com/foundryvtt/dnd5e/wiki/Activities). Of your 319 SRD spells, three run as rules, each written by hand. | Formulas for nature and effects as data for editions, meeting at shared verbs: move, harm, heal, feed, spend time. |
| [Processes 7](https://github.com/merely-made/isocosm/blob/main/design_docs/doctrine.md#processes-7-time): speed comes from parallel passes and shards | Threads are worth at most the number of cores. Over two thirds of a Mesocosm step is outside the sim, and inside it about two thirds goes to how the state is stored. | Cut the copying and checking, change the storage, and then add threads. |
| [Mesocosm 5](https://github.com/merely-made/isocosm/blob/main/design_docs/doctrine.md#mesocosm-5-defaults): the A1 preset’s short lives, with rounds set separately | Case 1077 ruled for real lifespans, and this default kept the short ones that kill the creature you’re playing. A round lasts 60 minutes in a world started from the command line and a whole year in one founded in the editor. | Choose lifespans and rounds together, so a round holds a few generations. |

## What I ran and what I didn’t

- I read main as of last night, including three commits that landed while I was writing. The population solver isn’t on GitHub, so I only read about it, and its 16 ms was measured on your Ryzen.
- Everything else ran on a four-core cloud machine with a software renderer. Shares of time are solid, seconds are rough, and I can’t judge frame rates.
- I compared short and real lifespans with eight rules left out of both runs, because the real-lifespan rates refuse them.
- My grouped model is 61 lines of throwaway code, saved in the project files as games-review/cohorts.rs.
- I ran Isocosm and Mesocosm and only read Eponym and Mordial. I founded Mill Ford but didn’t play a party in it, and I didn’t run the network table or the test suites.
- What developers say about their own games is taken at its word.
