use crate::{Context, RoomExt};
use file_format::FileFormat;
use fuuka_bot_args::bot::BotCommand;
use matrix_sdk::{
    Room,
    event_handler::Ctx,
    media::{MediaFormat, MediaRequestParameters},
    ruma::events::{
        AnyMessageLikeEvent, AnyTimelineEvent,
        reaction::ReactionEventContent,
        relation::Annotation,
        room::{
            MediaSource,
            message::{MessageType, OriginalRoomMessageEvent, RoomMessageEvent},
        },
    },
};

#[tracing::instrument(name = "bot", skip(ev, room, context), err)]
pub async fn process(
    ev: &OriginalRoomMessageEvent,
    room: &Room,
    context: &Ctx<Context>,
    command: BotCommand,
) -> anyhow::Result<()> {
    let client = room.client();

    {
        let sender = &ev.sender;
        let admin = context.admin_user.as_ref();

        if admin != Some(sender) {
            return Ok(());
        };
    }

    match command {
        BotCommand::SetAvatar => {
            let Some(ev) = room.in_reply_to_event(ev).await? else {
                room.send_requires_reply().await?;
                return Ok(());
            };

            if let AnyTimelineEvent::MessageLike(AnyMessageLikeEvent::RoomMessage(
                RoomMessageEvent::Original(ev),
            )) = ev
                && let MessageType::Image(content) = ev.content.msgtype
            {
                match content.source {
                    MediaSource::Plain(owned_mxc_uri) => {
                        client
                            .account()
                            .set_avatar_url(Some(&owned_mxc_uri))
                            .await?;
                    }
                    MediaSource::Encrypted(encrypted_file) => {
                        let media = client.media();
                        let request = MediaRequestParameters {
                            source: MediaSource::Encrypted(encrypted_file),
                            format: MediaFormat::File,
                        };
                        let data = media.get_media_content(&request, true).await?;

                        let format = FileFormat::from_bytes(&data);
                        let mimetype = format.media_type();

                        let response = media.upload(&mimetype.parse()?, data, None).await?;
                        client
                            .account()
                            .set_avatar_url(Some(&response.content_uri))
                            .await?;
                    }
                }
            } else {
                anyhow::bail!("The replied to event is not an image!");
            }
        }
        BotCommand::SetDisplayName { display_name } => {
            client
                .account()
                .set_display_name(Some(&display_name))
                .await?;
        }
        BotCommand::SetStatus { text, emoji } => {
            client
                .account()
                .set_status(emoji.unwrap_or_default(), text.unwrap_or_default())
                .await?;
        }
    }

    room.send(ReactionEventContent::new(Annotation::new(
        ev.event_id.clone(),
        "✅".to_string(),
    )))
    .await?;

    Ok(())
}
