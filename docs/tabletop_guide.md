# Playing and running a campaign


A voxel tabletop you share with friends. You build a world out of blocks
together, make characters in it, walk around it in third person, and play
your campaign there. Anyone at the table can help build, write and run it. The
world is one saved file, and it works over an ordinary network, the internet
or Reticulum.

```sh
cargo run --release -p isocosm-genet
```

## Start

The first screen lists your campaigns. To make one, give it a name, choose the
rules (D&D SRD 5.1, Pathfinder or Ars Magica), the kind of land and a size,
and press **Make campaign**. You arrive on empty ground as the GM. The land is
divided into regions about half a kilometer (2,048 feet) on a side, from four
in a small campaign to sixty-four in a large one.

Instead of empty land you can choose a place with people already living there,
such as Mill Ford, a hamlet at a river crossing. It opens on the same map with
its villagers standing among their houses, each played by the GM until someone
takes them over. Its ground is finer, three cells to the foot, so slopes and
banks are smoother; sizes are still shown and set in feet. Something you saved
with **Copy** in a campaign on empty land comes out a third of the size there,
because a saved copy counts cells.

Campaigns are saved as you play, in the `Isocosm` folder in your documents,
which is also where the files you exchange go, or in a `campaigns` folder
beside where you start the app if there is one. A campaign is its `.cosm`
file and the `.cosm.history` file beside it: copy both, or use **Files** to
save the whole campaign as one. A campaign file put in that folder is on the
start screen the next time it opens. A campaign from an earlier version ends in
`.family` and is renamed the first time you open it; campaigns an earlier
version kept in the application's own folder are moved here when the app
starts.
**Rename** and **Put away** sit under each campaign; putting one away moves it
to a `put away` folder beside the others, and it can be brought back.

## Build

Open **Build** beside the map, or press B.

| Tool | Does |
| --- | --- |
| Place, Remove, Paint | adds, digs out or changes blocks, as single blocks, floors, room walls or balls; drag to stretch |
| Pieces | puts down houses, trees, furniture and other ready-made things in a size and material you choose |
| Ground, Water | raises, lowers, smooths and levels land; fills and drains water |
| Loosen, Objects | turns blocks into one loose object, then picks it up, moves it or turns it |
| Copy | keeps a box of what you built, to put down again anywhere |

Undo and redo (Cmd+Z, Cmd+Shift+Z) take back your own changes and leave other
people's alone. The GM chooses who may build, and where.

## People and rules

**People** adds characters and creatures and says who plays them. Before you
choose a spot, pick a look to start from; **Body, hair and colours** opens the
choices that change it. The picture shows the result and **Turn them** shows the
other sides. **Change how they look** does the same for a character you play, or for
any character if you are a GM, and the look travels in the character's file. A
character's sheet opens beside the map when you pick them. **Make a character** fills it
in from the edition's own choices, **Use a creature** takes one from the
bestiary, and the sheet's buttons roll its checks, attacks and spells. Every
roll goes into the table's log.

The GM can change any sheet, move anyone and end any turn, and acts for
everyone no player has. A player can let the GM act for their character too,
with **A GM may play them too** in **People**, and turn it off again. Choosing
someone else under **Played by** asks the character's player first.

If a player is away and has not allowed that, the GM can press **Play on with a
copy**. The copy takes the character's place on the map and is a character of
its own. When the player comes back they choose **Keep what happened**, which
makes the copy's story, sheet and belongings the character's, or **Leave it
out**, which drops them and counts the time as downtime.

Ars Magica campaigns also get an open catalog of abilities, Virtues, Flaws,
spells, equipment, templates and creatures. Some Virtues, Flaws, spells and
creature powers are described for the table to rule on; the app does not
calculate those. To learn from another player's character, that character
presses **Offer to teach for a season** first.

## Play

Pick your character and press F to follow them. Walk with W A S D, the arrows
or a right-click, turn the view with Q and E, and zoom by scrolling. Walking off
the edge of a region takes you into the next one, and your view goes with you.
Press **Look inside** (C) to take off roofs and see into rooms and cellars.
The GM sees everyone in **People**, wherever they are, and can go to them or
bring them to the region on screen.
**Set aside** takes a character off the map; **Put on the map** brings a player's
character back where they stood.

The GM presses **Start a fight**, chooses who is in it and rolls initiative.
On your turn the map marks where you can go. **End turn** passes play on, and
everyone outside the fight can keep moving.

In a D&D fight your turn has an action, a bonus action, a reaction and your
speed, and the strip above the map shows what is left. The sheet offers Dash,
Dodge, Disengage and Help, and every roll can have advantage or disadvantage.
Out of turn you can still strike once with your reaction. A character at 0 hit
points falls unconscious and rolls death saves; a creature from the bestiary
goes down. The GM is not held to these limits and can give anyone another
action. Casting a spell spends its slot and writes its text in the log. Magic
Weapon, Fire Bolt and Shatter are worked out for you, and the table decides
what the others do.

## Story

**Story** holds the table's talk, with whispers, dice (`/roll 2d6+3`) and
narration, and a journal of people, places, things and events. Entries can be
linked, tagged, pinned to the map, and kept from chosen players until you
reveal them.

## Friends

Playing together uses your [Djinn](https://github.com/merely-made/graphshell/tree/main/host/ports/mere-resident)
identity, so each of you needs Djinn open and unlocked. The first time, Djinn
asks whether Isocosm may use it: say yes, then try again. Everything else works
without Djinn.

1. Your friend opens **Join a friend's table**, enters a name, presses
   **Make my code** and sends you the code.
2. You open **Friends**, choose this network, the internet or Reticulum, press
   **Open this table to friends**, then **Paste a friend's code**. You get an
   invitation to send back. Only that friend can use it, for seven days;
   after that, **New invitation** beside their name makes another.
3. They paste it and join.

A code or invitation saved as a file goes to the `Isocosm` folder in your
documents, beside your campaigns, and never replaces one already there.

Everyone needs the same version of Isocosm. What a friend does while you are
away is kept and sent when your table opens again, up to 64 actions; answering
a question, such as whether someone may take a character, needs you both to be
there. Whoever is hosting can make a friend a GM together with them, or remove
a friend, which leaves their characters for others to play. Nobody can take the
GM's seat from whoever made the campaign.

## Files

**Files** saves and brings in characters, creatures, items, ground, the
journal and whole campaigns, each as its own file. Ground and buildings also
travel as MagicaVoxel `.vox`, and a character's look as a `.glb` 3D model. A
character keeps their identity and history in every campaign that opens them.
A piece of ground up to 512 feet on a side goes both ways; a whole region is
saved as `.vox` for other tools. Changes a player's file would make to a sheet
wait for the GM. Files go to and come from the `Isocosm` folder in your
documents, where campaigns are kept too. What each file holds is in [exchange formats](exchange_formats.md).

## Limits

| What | Most |
| --- | --- |
| Characters a player adds for themselves | 8 living |
| Saved copies of what you built | 32, of 20,000 blocks each and 80,000 together |
| One file | 16 MB; 1.5 MB when you are at a friend's table |
| One journal entry | 4,000 letters and 8 tags |

## Books and world rulings

An Ars Magica campaign made on the start screen has the books in `packs/` that
extend `ars5`. In **World tools**, **Configure rules** turns optional rules on
and settles amendments that disagree, a book's **Contents** opens its
sections, and **Keep as a reference** saves one in the campaign. Books of
earlier editions are labeled **3e reference** or **4e reference**. To add a
book of your own, put its pack beside the others with `extends = "ars5"` in its
manifest before starting the app
([content packs plan](../design_docs/2026-10-28_content_packs_plan.md#cp6-ars-books-in-a-living-campaign)).
Friends receive only what the host shows them; joining installs nothing.

The Ars Magica catalog in `packs/ars5-open-catalog` is made from the open text
that Atlas Games released. To rebuild it, fetch that text at the revision named
in [SOURCE-NOTICES.md](../SOURCE-NOTICES.md) and run
`python3 scripts/extract_ars_records.py --source <folder>`; `--check` compares
instead of writing.

**World tools** also lets the GM rule any of the spells that change the world
itself, such as fire, walls and shattered stone. **World materials** says what
a pack's material is in this world.
