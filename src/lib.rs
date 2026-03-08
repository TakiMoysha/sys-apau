pub mod protocol {
    use serde::Serialize;

    #[derive(Debug, Clone, Serialize)]
    struct APAUBlock {
        #[serde(skip_serializing_if = "Option::is_none")]
        pub name: Option<String>,
    }

}
