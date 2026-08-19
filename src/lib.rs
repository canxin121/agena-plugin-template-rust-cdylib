use agena_plugin_sdk::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, ToolInput)]
#[serde(deny_unknown_fields)]
struct HelloInput {
    #[arg(trim, non_empty)]
    name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct HelloOutput {
    message: String,
}

#[derive(Default)]
struct ExamplePlugin;

#[agena_plugin(
    namespace = "agena",
    name = "template_cdylib",
    version = env!("CARGO_PKG_VERSION"),
    summary = "Production-ready Agena cdylib plugin repository template and release fixture.",
    export = cdylib
)]
impl ExamplePlugin {
    #[tool(
        name = "hello",
        summary = "Return a friendly greeting.",
        read_only,
        concurrency_safe
    )]
    async fn hello(&self, input: &HelloInput) -> Result<HelloOutput> {
        Ok(HelloOutput {
            message: format!("Hello, {}!", input.name),
        })
    }
}
