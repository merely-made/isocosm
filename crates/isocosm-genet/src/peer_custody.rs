use crate::family_table::invite::{RECORD_SALT, TABLE_LABEL, TERMS};
use castellan_client::custody::CustodyRefusal;
use castellan_client::custody_client::CustodyClientError;
use castellan_client::custody_identity::CustodyIdentity;
use graphshell_host::invitation::Signer;
use ostiary::app_admission::AppAdmissionError;
use ostiary::app_client::AppClientError;
use ostiary::declaration::{
    AppDeclaration, CustodyOperation as Op, CustodyUse, NamePattern, SaltPattern, SaltUse,
};
use std::sync::Arc;

fn declaration(hosting: bool, records: bool) -> AppDeclaration {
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

/// What keeping campaigns on all of a person's devices asks of Djinn, with
/// what hosting a table asks, so that one yes covers both.
pub(crate) fn for_devices() -> AppDeclaration {
    let mut declared = declaration(true, false);
    declared.routes.extend(["reservoir", "mere/worlds"].map(NamePattern::exact));
    declared.routes.push(NamePattern::prefix("mere/worlds/"));
    declared
}

/// What listing a campaign's community asks of Djinn, with what this
/// application asks already.
pub(crate) fn for_communities() -> AppDeclaration {
    let mut declared = declaration(true, false);
    declared.routes.extend(["reservoir", "mere/worlds"].map(NamePattern::exact));
    declared.routes.push(NamePattern::exact("mere/communities"));
    declared
}

const CLOSED: &str = "Playing with friends uses your Djinn identity. Open Djinn, unlock it, and try again.";
const ASKING: &str =
    "Djinn has to let Isocosm use your identity. Say yes in Djinn, then try again.";
const ANOTHER: &str =
    "This table was shared with a different Djinn identity. Choose that one in Djinn and try again.";

#[derive(Clone)]
pub(crate) struct TableIdentity {
    pub signer: Arc<dyn Signer + Send + Sync>,
}

impl TableIdentity {
    pub(crate) fn is(&self, owner: Option<[u8; 32]>) -> bool {
        owner.is_none_or(|owner| self.signer.master_public_key().to_bytes() == owner)
    }
}

pub(crate) fn for_sharing(owner: Option<[u8; 32]>) -> Result<TableIdentity, String> {
    owned(connect(declaration(true, false)), owner)
}

fn refusal(error: CustodyClientError) -> String {
    use CustodyClientError::{Absent, Refused, Transport};
    match error {
        Absent(AppClientError::Admission(refused)) | Transport(AppClientError::Admission(refused)) => {
            match refused {
                AppAdmissionError::NotAllowed(_)
                | AppAdmissionError::AwaitingConsent(_)
                | AppAdmissionError::RouteNotGranted { .. } => ASKING.into(),
                other => format!("Djinn turned Isocosm away: {other}"),
            }
        },
        Refused(CustodyRefusal::NotGranted { .. }) => ASKING.into(),
        pending if pending.is_pending() => CLOSED.into(),
        other => format!("Djinn could not share your identity: {other}"),
    }
}

fn owned<C: Signer + Send + Sync + 'static>(
    held: Result<C, CustodyClientError>,
    owner: Option<[u8; 32]>,
) -> Result<TableIdentity, String> {
    let signer = Arc::new(held.map_err(refusal)?);
    let found = TableIdentity { signer };
    match found.is(owner) {
        true => Ok(found),
        false => Err(ANOTHER.into()),
    }
}

fn persona_argument() -> Option<String> {
    let args: Vec<String> = std::env::args().collect();
    args.iter().position(|a| a == "--persona").and_then(|i| args.get(i + 1)).cloned()
}

pub(crate) fn identity(
    hosting: bool,
    records: bool,
    authoring_salt: Option<String>,
) -> Result<CustodyIdentity, String> {
    let mut declared = declaration(hosting, records);
    if let Some(salt) = authoring_salt {
        declared.custody.operations.extend([Op::Sign, Op::Attest]);
        declared
            .custody
            .acts
            .push(SaltUse::persona(SaltPattern::Exact(salt)));
    }
    connect(declared).map_err(|error| format!("the custody identity is unavailable: {error}"))
}

fn connect(declared: AppDeclaration) -> Result<CustodyIdentity, CustodyClientError> {
    let persona = persona_argument().map(personae::vault::ProfileId);
    CustodyIdentity::connect_declared_as("isocosm", declared, persona)
}

#[cfg(test)]
mod tests {
    use super::*;
    use personae::IdentityProvider;

    #[test]
    fn sharing_waits_for_the_identity_a_table_was_shared_with() {
        let refused = |error| owned::<personae::InMemoryProvider>(Err(error), None).err().unwrap();
        assert_eq!(refused(CustodyClientError::Absent(AppClientError::Closed)), CLOSED);
        assert_eq!(refused(CustodyRefusal::Locked.into()), CLOSED);
        let unasked = AppAdmissionError::NotAllowed(ostiary::app_admission::AppId::new("isocosm"));
        assert_eq!(refused(AppClientError::Admission(unasked).into()), ASKING);
        let what = "sign".to_owned();
        assert_eq!(refused(CustodyRefusal::NotGranted { what }.into()), ASKING);
        assert!(refused(CustodyRefusal::NoWallet.into()).contains("wallet"));
        let held = || Ok(personae::InMemoryProvider::from_seed([5; 32]));
        let mine = owned(held(), None).unwrap().signer.master_public_key().to_bytes();
        assert!(owned(held(), Some(mine)).is_ok());
        assert_eq!(owned(held(), Some([7; 32])).err().unwrap(), ANOTHER);
    }

    #[test]
    fn personal_shelves_do_not_grant_community_access_or_the_converse() {
        let can = |app: AppDeclaration, route: &str| {
            app.routes.iter().any(|pattern| pattern.matches(route))
        };
        let shelf = "mere/worlds/585c9031-d33c-4a23-920f-7b1ebd2dc8c0";
        assert!(can(for_devices(), shelf));
        assert!(!can(for_devices(), "mere/communities"));
        assert!(can(for_communities(), "mere/communities"));
        assert!(!can(for_communities(), shelf));
        assert!(!can(for_communities(), "mere/communities/private"));
    }

    #[test]
    fn packaged_grants_match_each_role_and_pin_the_signed_app() {
        use ostiary::declaration::AppGrant;
        for (host, records, json) in [
            (false, false, include_str!("../packaging/macos/guest.json")),
            (true, false, include_str!("../packaging/macos/host.json")),
            (
                true,
                true,
                include_str!("../packaging/macos/replica-host.json"),
            ),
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
            assert_eq!(
                (pin.team.as_str(), pin.identifier.as_str()),
                ("HWVZ5S7ACJ", "com.merely.isocosm")
            );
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
