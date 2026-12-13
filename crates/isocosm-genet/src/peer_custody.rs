//! Identity operations the table declares to Djinn on its application connection.

use crate::family_table::invite::{RECORD_SALT, TABLE_LABEL, TERMS};
use castellan_client::custody_identity::CustodyIdentity;
use ostiary::declaration::{
    AppDeclaration, CustodyOperation as Op, CustodyUse, NamePattern, SaltPattern, SaltUse,
};

fn declaration(hosting: bool, records: bool) -> AppDeclaration {
    // The table's carrier is this device's, listed in its documents under
    // the table's label (dramatis persona document D94).
    let mut custody = CustodyUse {
        operations: [
            Op::Status,
            Op::WatchLock,
            Op::DeviceCarrierKey,
            Op::Documents,
            Op::PublishDeviceEntries,
        ]
        .into(),
        device_labels: vec![NamePattern::exact(TABLE_LABEL)],
        ..Default::default()
    };
    if hosting {
        custody.operations.insert(Op::Sign);
        custody
            .acts
            .push(SaltUse::persona(SaltPattern::DelegationScope(
                TERMS.domain.into(),
            )));
        if records {
            // Signed in custody and attested on the replica's card (D92).
            custody.operations.insert(Op::Attest);
            custody
                .acts
                .push(SaltUse::persona(SaltPattern::Exact(RECORD_SALT.into())));
        }
    }
    AppDeclaration {
        routes: vec![NamePattern::exact(castellan_client::custody::CUSTODY_ROUTE)],
        custody,
        ..Default::default()
    }
}

pub(super) fn identity(hosting: bool, records: bool, authoring_salt: Option<String>) -> Result<CustodyIdentity, String> {
    let persona = super::arg("--persona").map(personae::vault::ProfileId);
    let mut declared = declaration(hosting, records);
    if let Some(salt) = authoring_salt {
        declared.custody.operations.extend([Op::Sign, Op::Attest]);
        declared.custody.acts.push(SaltUse::persona(SaltPattern::Exact(salt)));
    }
    CustodyIdentity::connect_declared_as("isocosm", declared, persona)
        .map_err(|error| format!("the custody identity is unavailable: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packaged_grants_match_each_role_and_pin_the_signed_app() {
        use ostiary::declaration::AppGrant;
        for (host, records, json) in [
            (false, false, include_str!("../packaging/macos/guest.json")),
            (true, false, include_str!("../packaging/macos/host.json")),
            (true, true, include_str!("../packaging/macos/replica-host.json")),
        ] {
            let grant: AppGrant = serde_json::from_str(json).unwrap();
            grant.validate().unwrap();
            let requested = declaration(host, records);
            assert_eq!(grant.app.as_str(), "isocosm");
            assert_eq!(grant.routes, requested.routes);
            assert_eq!(grant.custody.operations, requested.custody.operations);
            assert_eq!(grant.custody.secrets, requested.custody.secrets);
            assert_eq!(grant.custody.device_labels, requested.custody.device_labels);
            assert_eq!(grant.custody.acts, requested.custody.acts);
            let pin = grant.identity.unwrap().macos.unwrap();
            assert_eq!((pin.team.as_str(), pin.identifier.as_str()), ("HWVZ5S7ACJ", "com.merely.isocosm"));
        }
    }

    #[test]
    fn only_the_replication_host_requests_the_record_key() {
        for (host, records) in [(false, false), (true, false), (true, true)] {
            let wants = declaration(host, records).custody;
            assert!(wants.secrets.is_empty(), "the table releases no key");
            assert_eq!(wants.device_labels, vec![NamePattern::exact(TABLE_LABEL)]);
            assert_eq!(
                wants
                    .acts
                    .iter()
                    .any(|key| *key == SaltUse::persona(SaltPattern::Exact(RECORD_SALT.into()))),
                records
            );
            assert_eq!(wants.operations.contains(&Op::Sign), host);
            assert_eq!(wants.acts.len(), usize::from(host) + usize::from(records));
        }
    }
}
