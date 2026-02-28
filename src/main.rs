use std::{collections::HashMap, env::current_dir, fs::{File, create_dir_all}, io::Write, path::Path};

use chrono::Utc;
use serde::{Deserialize, Serialize};

type ConversationCollection = HashMap<String, Vec<ChatMessage>>;

#[derive(Deserialize)]
struct ChatItem {
  #[serde(alias = "To")]
  to: Option<String>,

  #[serde(alias = "From")]
  from: Option<String>,

  #[serde(alias = "Media Type")]
  media_type: String,

  #[serde(alias = "Created")]
  created: chrono::DateTime<Utc>,

  #[serde(alias = "Text")]
  text: Option<String>,
}

#[derive(Deserialize)]
struct ChatHistoryDocument {
  #[serde(alias = "Received Saved Chat History")]
  received_saved: Vec<ChatItem>,

  #[serde(alias = "Sent Saved Chat History")]
  sent_saved: Vec<ChatItem>,

  #[serde(alias = "Received Unsaved Chat History")]
  received_unsaved: Vec<ChatItem>,

  #[serde(alias = "Sent Unsaved Chat History")]
  sent_unsaved: Vec<ChatItem>,
}

struct ChatMessage {
  sent_by_self: bool,
  text: String,
  created: chrono::DateTime<Utc>,
}

fn main() {
  let self_name = "Me";
  let input_file = File::open("chat_history.json").unwrap();
  let mut doc: ChatHistoryDocument = serde_json::from_reader(&input_file).unwrap();
  let mut all = Vec::new();

  all.append(&mut doc.received_saved);
  all.append(&mut doc.received_unsaved);
  all.append(&mut doc.sent_saved);
  all.append(&mut doc.sent_unsaved);

  all.sort_by_key(|item| item.created);

  let conversations: ConversationCollection = all.iter().fold(HashMap::new(), |mut acc, next| {
    let from = &next.from;
    let to = &next.to;
    let conversation_key = from.clone().or(to.clone()).expect("Expected a conversation key");
    let entry = acc.entry(conversation_key.to_string()).or_insert(Vec::new());

    assert!(to.is_some() != from.is_some());

    let message = ChatMessage {
        sent_by_self: to.is_some(),
        text: next.text.clone().unwrap_or_default(),
        created: next.created,
    };

    entry.push(message);

    acc
  });

  let base_dir = current_dir().unwrap().join("chats");

  create_dir_all(&base_dir).unwrap();

  for (key, chats) in conversations {
    let mut file = File::create(&base_dir.join(format!("{}.txt", key))).unwrap();
    let mut buf = String::new();

    for chat in chats {
      let name = if chat.sent_by_self {
        self_name.to_string()
      } else {
        key.clone()
      };
      let text = chat.text;
      let time_str = chat.created.format("%Y-%m-%d %H:%M:%S");

      let item_str = format!("{time_str}
{name}: {text}

");

      buf += &item_str;
    }

    file.write_all(buf.as_bytes()).unwrap();
  }
}
