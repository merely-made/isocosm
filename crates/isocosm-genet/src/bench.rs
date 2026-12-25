use crate::family_table::FamilyTable;
use cosmograph::{
    Command, Execution, Founding, Session,
    schema::{Id, Method},
};
use cosmograph_host::world::World;
use isocosm_native::{
    founding::{Campaign, NativeWorld, PackSet},
    native::GameBindings,
};

#[path = "../../isocosm-native/tests/native_founding/fixture.rs"]
mod campaign_content;

const BAND: &str = "party:band";
const MEMBER: &str = "relation:member-of-band";

fn native_table_fixture() -> (
    World,
    Id,
    Id,
    isocosm_native::founding::Content,
    Option<isocosm_native::founding::GenerationOrigin>,
) {
    let mut genesis = Founding {
        seed: 11,
        sites: 3,
        population: 24,
        cohort_size: 1,
        lineages: 3,
        ecology: true,
        bodies: Some(Default::default()),
        played: Some(cosmograph::directing::Played {
            lineage: 1,
            region_sites: 1,
        }),
        ..Default::default()
    }
    .generate()
    .unwrap();
    genesis.rules.relations.insert(MEMBER.into());
    genesis
        .rules
        .party_relations
        .insert(BAND.into(), MEMBER.into());
    genesis.validate().unwrap();

    let prepared =
        Campaign::from_draft_bench(genesis, &campaign_content::draft(), Execution::Individuals)
            .unwrap();
    let saved = prepared.campaign.save();
    let content = prepared.campaign.content().clone();
    let origin = saved.origin.clone();
    let session = Session::load(saved.native, Execution::Individuals).unwrap();
    let world = World::new(session);
    let bodies: Vec<Id> = world
        .read(|session| {
            session
                .sim
                .state()
                .population
                .groups
                .iter()
                .filter(|(_, group)| group.entity.method == Method::Deliberative)
                .map(|(first, _)| *first)
                .take(2)
                .collect()
        })
        .unwrap();
    assert_eq!(
        bodies.len(),
        2,
        "the seed-11 table fixture supplies two bodies"
    );

    let mut participants = Vec::new();
    for body in bodies {
        let joined = world.command(Command::Join).unwrap();
        let participant: Id = joined
            .strip_prefix("participant:")
            .unwrap()
            .parse()
            .unwrap();
        world
            .command(Command::Take {
                participant,
                critter: body,
            })
            .unwrap();
        participants.push(participant);
    }
    (world, participants[0], participants[1], content, origin)
}

pub(crate) fn bench_family_table() -> FamilyTable {
    bench_family_table_with_edition(isocosm_native::founding::default_edition(), Some([0x11; 32])).0
}

pub(crate) fn bench_family_table_with_edition(
    edition: PackSet,
    player_key: Option<[u8; 32]>,
) -> (FamilyTable, u64) {
    bench_family_table_at(edition, player_key, None)
}

pub(crate) fn bench_family_table_at(
    edition: PackSet,
    player_key: Option<[u8; 32]>,
    ledger: Option<&std::path::Path>,
) -> (FamilyTable, u64) {
    let (world, host, player, mut content, origin) = native_table_fixture();
    content.edition = edition;
    let table = isonetry::NativeTable {
        version: 1,
        game: GameBindings::decode(&[]).unwrap().encode().unwrap(),
        host_participant: host,
        peers: player_key.into_iter().map(|endpoint| isonetry::native_table::PeerParticipant {
            endpoint, participant: player,
        }).collect(),
        boards: Vec::new(),
    };
    let (session, _) = world.into_parts().unwrap();
    let native = NativeWorld::from_session(&session, content, origin).unwrap();
    (FamilyTable::seated(&native, &table, ledger).unwrap(), player)
}
