use teloxide::{
    types::{KeyboardButton, KeyboardMarkup, Message},
    utils::command::BotCommands,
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
    Avvisami(String),
    /// Lista dei tuoi avvisi di superamento soglia
    #[command(alias = "lista_avviso", hide_aliases)]
    ListaAvvisi,
    /// Cambia la regione da monitorare
    #[command(alias = "regione", hide_aliases)]
    CambiaRegione,
    /// Rimuovi un avviso per la stazione
    #[command(alias = "rimuovi_avvisi", hide_aliases)]
    RimuoviAvviso(String),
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

#[cfg(test)]
mod tests {
    use super::*;

    fn message(chat: serde_json::Value, text: &str) -> Message {
        serde_json::from_value(serde_json::json!({
            "message_id": 1,
            "date": 1_767_225_600,
            "chat": chat,
            "text": text,
        }))
        .unwrap()
    }

    #[test]
    fn persistent_keyboard_routes_its_labels_only_in_private_chats() {
        let keyboard = private_chat_keyboard();
        assert!(keyboard.is_persistent && keyboard.resize_keyboard);
        let private_chat = serde_json::json!({"id": 1, "type": "private", "first_name": "Test"});
        let commands = keyboard.keyboard[0]
            .iter()
            .map(|button| command_from_keyboard(message(private_chat.clone(), &button.text)))
            .collect::<Vec<_>>();
        assert!(matches!(
            commands.as_slice(),
            [
                Some(Command::Stazioni),
                Some(Command::ListaAvvisi),
                Some(Command::CambiaRegione)
            ]
        ));
        assert!(command_from_keyboard(message(private_chat, "Cesena")).is_none());

        let group = serde_json::json!({"id": -2, "type": "group", "title": "Test"});
        assert!(command_from_keyboard(message(group, "Stazioni")).is_none());
    }
}
