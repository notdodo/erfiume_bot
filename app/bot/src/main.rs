use aws_config::BehaviorVersion;
use aws_sdk_dynamodb::Client as DynamoDbClient;
use lambda_runtime::{Error as LambdaError, LambdaEvent, service_fn};
use serde_json::{Value, json};
use teloxide::{
    RequestError,
    dispatching::{HandlerExt, UpdateFilterExt, UpdateHandler},
    dptree::deps,
    prelude::{Bot, Requester, Update, dptree},
    respond,
    types::Me,
};
use tracing::instrument;
use tracing_subscriber::EnvFilter;
mod commands;
mod logging;
mod station;

struct AppState {
    dynamodb_client: DynamoDbClient,
    bot: Bot,
    me: Me,
    handler: UpdateHandler<RequestError>,
}

fn build_handler() -> UpdateHandler<RequestError> {
    dptree::entry()
        .branch(
            Update::filter_message()
                .branch(
                    dptree::entry()
                        .filter_command::<commands::Command>()
                        .endpoint(commands::commands_handler),
                )
                .branch(
                    dptree::filter_map(commands::command_from_keyboard)
                        .endpoint(commands::commands_handler),
                )
                .branch(dptree::endpoint(|msg, bot, dynamodb_client| async move {
                    commands::message_handler(&bot, &msg, &dynamodb_client).await?;
                    respond(())
                })),
        )
        .branch(Update::filter_callback_query().endpoint(commands::callback_query_handler))
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), LambdaError> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env()) // Enable log level filtering via `RUST_LOG` env var
        .json()
        .with_current_span(false) // Optional: Exclude span information
        .with_span_list(false) // Optional: Exclude span list
        .with_target(false)
        .without_time()
        .init();

    let bot = Bot::from_env();
    let (me, aws_cfg) = tokio::join!(
        bot.get_me(),
        aws_config::defaults(BehaviorVersion::latest()).load()
    );
    let me = me?;
    let dynamodb_client = DynamoDbClient::new(&aws_cfg);

    let app_state = AppState {
        dynamodb_client,
        bot,
        me,
        handler: build_handler(),
    };

    lambda_runtime::run(service_fn(|event: LambdaEvent<Value>| async {
        lambda_handler(&app_state, event).await
    }))
    .await?;
    Ok(())
}

#[instrument(skip(app_state, event))]
async fn lambda_handler(
    app_state: &AppState,
    event: LambdaEvent<Value>,
) -> Result<Value, LambdaError> {
    let outer_json: Value = serde_json::from_value(
        event
            .payload
            .get("body")
            .ok_or_else(|| LambdaError::from("Missing 'body' in event payload"))?
            .clone(),
    )?;
    let inner_json_str = outer_json
        .as_str()
        .ok_or_else(|| LambdaError::from("Expected 'body' to be a string"))?;
    let update: Update = serde_json::from_str(inner_json_str)?;
    logging::update_summary(&update);

    if let std::ops::ControlFlow::Break(Err(err)) = app_state
        .handler
        .dispatch(deps![
            app_state.me.clone(),
            app_state.bot.clone(),
            update,
            app_state.dynamodb_client.clone()
        ])
        .await
    {
        tracing::error!(error = ?err, "Handler error");
    }
    Ok(json!({
        "message": "Lambda executed successfully",
        "statusCode": 200,
    }))
}
