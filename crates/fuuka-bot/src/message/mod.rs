use fuuka_bot_args::Args;
use fuuka_bot_args::clap::Parser;
use matrix_sdk::event_handler::RawEvent;
use matrix_sdk::ruma::serde::Raw;
use matrix_sdk::{
    Room, RoomState,
    event_handler::Ctx,
    ruma::events::room::message::{
        AddMentions, ForwardThread, OriginalRoomMessageEvent, OriginalSyncRoomMessageEvent,
        RoomMessageEventContent,
    },
};
use url::Url;

use crate::matrix::pmp::PerMessageProfile;

pub mod command;
pub mod jerryxiao;
pub mod nahida;

/// Called when a message is sent.
pub async fn on_sync_message(
    ev: OriginalSyncRoomMessageEvent,
    room: Room,
    client: matrix_sdk::Client,
    context: Ctx<crate::Context>,
    raw: RawEvent,
) {
    // It should be a joined room.
    if room.state() != RoomState::Joined {
        return;
    }

    // Ignore messages from ourselves.
    if ev.sender == client.user_id().unwrap() {
        return;
    }

    let room_id = room.room_id().to_owned();
    let ev = ev.into_full_event(room_id);
    let raw = matrix_sdk::ruma::serde::Raw::<OriginalSyncRoomMessageEvent>::from_json(raw.0);

    tokio::spawn(async move {
        let result = process(&ev, &room, &context, &raw).await;

        if let Err(e) = result {
            send_error_content(&room, e, &ev).await;
        }
    });
}

async fn send_error_content(room: &Room, e: anyhow::Error, ev: &OriginalRoomMessageEvent) {
    if let Err(e) = room
        .send(
            RoomMessageEventContent::text_plain(format!("{e:#}")).make_reply_to(
                ev,
                ForwardThread::No,
                AddMentions::Yes,
            ),
        )
        .await
    {
        tracing::error!(
            room_id = %room.room_id(),
            "Unexpected error happened while sending error content: {e:#}"
        );
    }
}

#[tracing::instrument(
    name = "message",
    skip_all,
    fields(
        fuuka_bot.origin.event_id = %ev.event_id,
        fuuka_bot.origin.room_id = %room.room_id()
    )
)]
async fn process(
    ev: &OriginalRoomMessageEvent,
    room: &Room,
    context: &Ctx<crate::Context>,
    raw: &Raw<OriginalSyncRoomMessageEvent>,
) -> anyhow::Result<()> {
    let prefix = &context.prefix;
    let content = raw
        .get_field::<Raw<RoomMessageEventContent>>("content")
        .expect("m.room.message content deserialization should succeed")
        .expect("m.room.message event should have content");
    use matrix_sdk::ruma::events::room::message::sanitize::remove_plain_reply_fallback;
    let body = match content.get_field::<PerMessageProfile>("com.beeper.per_message_profile")? {
        Some(PerMessageProfile {
            has_fallback: true,
            displayname: Some(displayname),
            ..
        }) => {
            let prefix = format!("{displayname}:");
            remove_plain_reply_fallback(ev.content.body())
                .trim()
                .strip_prefix(&prefix)
                .unwrap_or_default()
                .trim()
        }
        _ => remove_plain_reply_fallback(ev.content.body()).trim(),
    };

    if let Some(content) = body.strip_prefix(prefix) {
        let content = content.trim();
        tracing::debug!(content, "Received a command request");
        let args = shell_words::split(content)?;
        let args = Args::try_parse_from(args);
        match args {
            Ok(args) => self::command::process(ev, room, context, args).await?,
            Err(e) => {
                let text = e.render().to_string();
                let html = format!(
                    "<p>A more nicely formatted version of help is avaliable at <a href = \"https://shadowrz.github.io/fuuka-bot/commands.html\">https://shadowrz.github.io/fuuka-bot/commands.html</a>.</p><pre><code>{text}</code></pre>",
                    text = html_escape::encode_text(&text)
                );
                let body = RoomMessageEventContent::text_html(text, html).make_reply_to(
                    ev,
                    ForwardThread::No,
                    AddMentions::Yes,
                );
                room.send(body).await?;
            }
        }
    } else if let Some(content) = body.strip_prefix("@Nahida ") {
        let content = content.trim();
        tracing::debug!(content, "Received a @Nahida request");
        let url = Url::parse(content)?;
        self::nahida::process(ev, room, context, url).await?;
    } else {
        self::jerryxiao::process(ev, room, context, body).await?;
    }

    Ok(())
}
