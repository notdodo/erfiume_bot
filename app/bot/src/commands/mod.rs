use teloxide::{
    types::{KeyboardButton, KeyboardMarkup, Message},
    utils::command::{BotCommands, ParseError},
};
pub(crate) mod context;
pub(crate) mod handlers;
pub(crate) mod utils;
pub(crate) use handlers::{callback_query_handler, commands_handler, message_handler};

#[derive(BotCommands, Clone)]
#[command(rename_rule = "snake_case")]
pub(crate) enum Command {
    /// Visualizza la lista dei comandi
    Help,
    /// Ottieni informazioni riguardanti il bot
    Info,
    /// Inizia ad interagire con il bot
    Start,
    /// Visualizza la lista delle stazioni disponibili
    Stazioni,
    /// Ricevi un avviso quando la soglia viene superata
    #[command(parse_with = parse_raw_argument)]
    Avvisami(String),
    /// Lista dei tuoi avvisi di superamento soglia
    #[command(alias = "lista_avviso", hide_aliases)]
    ListaAvvisi,
    /// Cambia la regione da monitorare
    #[command(alias = "regione", hide_aliases)]
    CambiaRegione,
    /// Rimuovi un avviso per la stazione
    #[command(alias = "rimuovi_avvisi", hide_aliases, parse_with = parse_raw_argument)]
    RimuoviAvviso(String),
}

// Teloxide's default String parser generates an unreachable error path on Rust 1.100.
fn parse_raw_argument(argument: String) -> Result<(String,), ParseError> {
    Ok((argument,))
}

const PRIVATE_CHAT_ACTIONS: [(&str, Command); 3] = [
    ("Stazioni", Command::Stazioni),
    ("I miei avvisi", Command::ListaAvvisi),
    ("Cambia regione", Command::CambiaRegione),
];

fn private_chat_keyboard() -> KeyboardMarkup {
    KeyboardMarkup::new([PRIVATE_CHAT_ACTIONS.map(|(label, _)| KeyboardButton::new(label))])
        .resize_keyboard()
        .persistent()
}

pub(crate) fn command_from_keyboard(message: Message) -> Option<Command> {
    if !message.chat.is_private() {
        return None;
    }

    let text = message.text()?;
    PRIVATE_CHAT_ACTIONS
        .into_iter()
        .find_map(|(label, command)| (text == label).then_some(command))
}
