//! The privileged contract names closed, positive policy requests, not Codex config.
#[cfg(feature = "datom")]
#[test]
fn codex_tool_policy_datoms_and_archives() {
    use meta_signal_flow::{Input, Output};
    use rkyv::rancor::Error;
    use datom_codec::{Actualizing, Budget, Datomizable, Potential};
    use protos::{Compactable, Protosizable, ReaderBudget};

    fn budget() -> Budget {
        Budget {
            remaining: 16384,
            reader: ReaderBudget::try_from(16384).unwrap(),
            depth: 0,
            maximum_depth: 1024,
        }
    }
    for input in [
        "Configure.CodexToolPolicy.{ { Mind core Sol } NoGrant }",
        "Configure.CodexToolPolicy.{ { Mind core Sol } Connector.connector_example }",
        "Configure.CodexToolPolicy.{ { Mind core Sol } Plugin.gmail@market }",
        "InspectCodexToolPolicy.{ Mind core Sol }",
    ] {
        let parsed = Potential::<Input>::from(input)
            .actualize(&mut budget())
            .unwrap();
        let bytes = rkyv::to_bytes::<Error>(&parsed).unwrap();
        assert_eq!(rkyv::from_bytes::<Input, Error>(&bytes).unwrap(), parsed);
        assert_eq!(parsed.datomize(vec![]).protosize().compact(), input);
    }
    for output in [
        "CodexToolPolicyInspected.{ { Mind core Sol } NoGrant }",
        "CodexToolPolicyPending.{ { Mind core Sol } NoGrant }",
        "ConfigureRefused.CodexToolPolicy.NativeThreadUnverified.{ Mind core Sol }",
        "ConfigureRefused.CodexToolPolicy.PluginIsolationUnavailable.gmail@market",
        "ConfigureRefused.CodexToolPolicy.NativeThreadActive.{ Mind core Sol }",
    ] {
        let parsed = Potential::<Output>::from(output)
            .actualize(&mut budget())
            .unwrap();
        let bytes = rkyv::to_bytes::<Error>(&parsed).unwrap();
        assert_eq!(rkyv::from_bytes::<Output, Error>(&bytes).unwrap(), parsed);
        assert_eq!(parsed.datomize(vec![]).protosize().compact(), output);
    }
    assert!(Potential::<Input>::from(
        "Configure.CodexToolPolicy.{ { Mind core Sol } Config.{ features.apps true } }"
    )
    .actualize(&mut budget())
    .is_err());
}
