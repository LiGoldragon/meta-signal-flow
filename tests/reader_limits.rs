//! Native reader limits are independent byte-valued configuration, not an
//! inferred part of ConfigureNexus.

use meta_signal_flow::{
    ClaudeHistoryTailBytes, CodexResponseBytes, ConfigurationChange, ConfigureRefusal, Input,
    Output,
};

#[test]
fn reader_limits_are_separate_configuration_values_on_the_signal_wire() {
    for change in [
        ConfigurationChange::ClaudeHistoryTailBytes(ClaudeHistoryTailBytes(0)),
        ConfigurationChange::ClaudeHistoryTailBytes(ClaudeHistoryTailBytes(2_097_152)),
        ConfigurationChange::CodexResponseBytes(CodexResponseBytes(0)),
        ConfigurationChange::CodexResponseBytes(CodexResponseBytes(16_777_216)),
    ] {
        let input = Input::Configure(change.clone());
        let bytes = rkyv::to_bytes::<rkyv::rancor::Error>(&input).unwrap();
        assert_eq!(
            rkyv::from_bytes::<Input, rkyv::rancor::Error>(&bytes).unwrap(),
            input
        );
        let output = Output::Configured(change);
        let bytes = rkyv::to_bytes::<rkyv::rancor::Error>(&output).unwrap();
        assert_eq!(
            rkyv::from_bytes::<Output, rkyv::rancor::Error>(&bytes).unwrap(),
            output
        );
    }
    for refused in [
        Output::ConfigureRefused(ConfigureRefusal::NegativeClaudeHistoryTailBytes),
        Output::ConfigureRefused(ConfigureRefusal::NegativeCodexResponseBytes),
    ] {
        let bytes = rkyv::to_bytes::<rkyv::rancor::Error>(&refused).unwrap();
        assert_eq!(
            rkyv::from_bytes::<Output, rkyv::rancor::Error>(&bytes).unwrap(),
            refused
        );
    }
}

#[test]
fn reader_limit_configure_datoms_keep_zero_negative_and_independence_explicit() {
    use datom_codec::{Actualizing, Budget, Datomizable, Potential};
    use protos::{Compactable, Protosizable, ReaderBudget};

    fn budget() -> Budget {
        Budget {
            remaining: 4096,
            reader: ReaderBudget::try_from(4096).unwrap(),
            depth: 0,
            maximum_depth: 1024,
        }
    }

    for (text, expected) in [
        (
            "Configure.ClaudeHistoryTailBytes.0",
            ConfigurationChange::ClaudeHistoryTailBytes(ClaudeHistoryTailBytes(0)),
        ),
        (
            "Configure.ClaudeHistoryTailBytes.2097152",
            ConfigurationChange::ClaudeHistoryTailBytes(ClaudeHistoryTailBytes(2_097_152)),
        ),
        (
            "Configure.CodexResponseBytes.0",
            ConfigurationChange::CodexResponseBytes(CodexResponseBytes(0)),
        ),
        (
            "Configure.CodexResponseBytes.16777216",
            ConfigurationChange::CodexResponseBytes(CodexResponseBytes(16_777_216)),
        ),
    ] {
        let input = Potential::<Input>::from(text)
            .actualize(&mut budget())
            .unwrap();
        assert_eq!(input, Input::Configure(expected));
        assert_eq!(input.datomize(vec![]).protosize().compact(), text);
    }
    for text in [
        "Configure.ClaudeHistoryTailBytes.-1",
        "Configure.CodexResponseBytes.-1",
    ] {
        let input = Potential::<Input>::from(text)
            .actualize(&mut budget())
            .unwrap();
        assert_eq!(input.datomize(vec![]).protosize().compact(), text);
    }
    for text in [
        "ConfigureRefused.NegativeClaudeHistoryTailBytes",
        "ConfigureRefused.NegativeCodexResponseBytes",
    ] {
        let output = Potential::<Output>::from(text)
            .actualize(&mut budget())
            .unwrap();
        assert_eq!(output.datomize(vec![]).protosize().compact(), text);
    }
}

#[test]
fn reader_limit_snapshot_states_configured_and_unconfigured_separately() {
    use datom_codec::{Actualizing, Budget, Datomizable, Potential};
    use meta_signal_flow::{
        ClaudeHistoryTailBytesConfiguration, CodexResponseBytesConfiguration,
        ConfiguredClaudeHistoryTailBytes, ConfiguredCodexResponseBytes,
    };
    use protos::{Compactable, Protosizable, ReaderBudget};

    fn budget() -> Budget {
        Budget {
            remaining: 16384,
            reader: ReaderBudget::try_from(16384).unwrap(),
            depth: 0,
            maximum_depth: 1024,
        }
    }

    let nexus = "{ /home/li/primary { /bin/stable /tmp/stable /tmp/stable.sock [ stable-model ] } { /bin/next /tmp/next /tmp/next.sock [ next-model ] } [] [] None None /tmp/curriculum.sock 60 None main }";
    let prior_fields = format!(
        "{nexus} [] [] Unconfigured Unconfigured Unconfigured 60000 [] [] [] None 30 None [] {{ 1 1 1 }} 32 3 Unconfigured [] [] guidance 64 []"
    );
    let expected = [
        (
            "Unconfigured Unconfigured",
            ClaudeHistoryTailBytesConfiguration::Unconfigured,
            CodexResponseBytesConfiguration::Unconfigured,
        ),
        (
            "Configured.0 Configured.4096",
            ClaudeHistoryTailBytesConfiguration::Configured(ClaudeHistoryTailBytes(0)),
            CodexResponseBytesConfiguration::Configured(CodexResponseBytes(4096)),
        ),
    ];
    for (tail, claude, codex) in expected {
        let snapshot = Potential::<meta_signal_flow::ConfigurationSnapshot>::from(format!(
            "{{ {prior_fields} {tail} }}"
        ))
        .actualize(&mut budget())
        .unwrap();
        assert_eq!(
            snapshot.configured_claude_history_tail_bytes,
            ConfiguredClaudeHistoryTailBytes(claude)
        );
        assert_eq!(
            snapshot.configured_codex_response_bytes,
            ConfiguredCodexResponseBytes(codex)
        );
        let output = Output::Configuration(snapshot);
        let bytes = rkyv::to_bytes::<rkyv::rancor::Error>(&output).unwrap();
        assert_eq!(
            rkyv::from_bytes::<Output, rkyv::rancor::Error>(&bytes).unwrap(),
            output
        );
        let text = output.datomize(vec![]).protosize().compact();
        assert_eq!(
            Potential::<Output>::from(text)
                .actualize(&mut budget())
                .unwrap(),
            output
        );
    }
}
