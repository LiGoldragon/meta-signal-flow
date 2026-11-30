//! Effort is independently configurable at model and permaflow scope.
use meta_signal_flow::{ConfigurationChange, Effort, Input, Model, ModelEffort};
#[test]
fn every_model_effort_round_trips_on_the_wire() {
    for effort in [
        Effort::Default,
        Effort::High,
        Effort::Medium,
        Effort::Low,
        Effort::ExtraHigh,
    ] {
        let input = Input::Configure(ConfigurationChange::ModelEffort(ModelEffort {
            model: Model::Astra,
            effort,
        }));
        let bytes = rkyv::to_bytes::<rkyv::rancor::Error>(&input).unwrap();
        assert_eq!(
            rkyv::from_bytes::<Input, rkyv::rancor::Error>(&bytes).unwrap(),
            input
        );
    }
}
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
enum PreviousEffort {
    Default,
    High,
    Medium,
    Low,
}

#[test]
fn extra_high_appends_without_moving_previous_effort_tags() {
    use rkyv::rancor::Error;
    for (previous, current) in [
        (PreviousEffort::Default, Effort::Default),
        (PreviousEffort::High, Effort::High),
        (PreviousEffort::Medium, Effort::Medium),
        (PreviousEffort::Low, Effort::Low),
    ] {
        let old = rkyv::to_bytes::<Error>(&previous).unwrap();
        let new = rkyv::to_bytes::<Error>(&current).unwrap();
        assert_eq!(old.as_slice(), new.as_slice());
        assert_eq!(rkyv::from_bytes::<Effort, Error>(&old).unwrap(), current);
    }
    let new = rkyv::to_bytes::<Error>(&Effort::ExtraHigh).unwrap();
    assert!(rkyv::from_bytes::<PreviousEffort, Error>(&new).is_err());
}

#[cfg(feature = "datom")]
#[test]
fn model_and_permaflow_efforts_have_concrete_datoms() {
    use datom_codec::{Actualizing, Budget, Datomizable, Potential};
    use meta_signal_flow::Output;
    use protos::{Compactable, Protosizable, ReaderBudget};
    let budget = || Budget {
        remaining: 16384,
        reader: ReaderBudget::try_from(16384).unwrap(),
        depth: 0,
        maximum_depth: 1024,
    };
    for effort in ["Default", "High", "Medium", "Low", "ExtraHigh"] {
        for change in [
            format!("ModelEffort.{{ Astra {effort} }}"),
            format!("Amend.{{ {{ Psyche core Fable }} Effort.{effort} }}"),
        ] {
            let input = format!("Configure.{change}");
            let parsed = Potential::<Input>::from(input.as_str())
                .actualize(&mut budget())
                .unwrap();
            assert_eq!(parsed.datomize(vec![]).protosize().compact(), input);

            let output = format!("Configured.{change}");
            let parsed = Potential::<Output>::from(output.as_str())
                .actualize(&mut budget())
                .unwrap();
            assert_eq!(parsed.datomize(vec![]).protosize().compact(), output);
        }
    }
    for invalid in ["xhigh", "Extra-High", "Max"] {
        for change in [
            format!("ModelEffort.{{ Astra {invalid} }}"),
            format!("Amend.{{ {{ Psyche core Fable }} Effort.{invalid} }}"),
        ] {
            let input = format!("Configure.{change}");
            assert!(
                Potential::<Input>::from(input.as_str())
                    .actualize(&mut budget())
                    .is_err(),
                "{input}"
            );
        }
    }
}
