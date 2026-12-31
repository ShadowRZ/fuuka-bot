//! Arguments avaliable for Fuuka Bot.
//!
//! This also re-exports [`clap`] for internal convenience.
pub use clap;

use matrix_sdk::{OwnedServerName, ruma::OwnedUserId};

#[derive(clap::Parser, Debug)]
#[command(
    disable_help_flag = true,
    arg_required_else_help = true,
    multicall = true
)]
pub enum Args {
    /// Print info about the bot.
    About,
    /// Send user profile infomation.
    Profile {
        /// The category to use.
        #[arg(value_enum)]
        category: self::profile::Category,
        /// Response type.
        #[arg(value_enum, default_value_t = self::profile::ResponseType::Current)]
        response_type: self::profile::ResponseType,
    },
    /// Ping the bot.
    Ping,
    /// Print a hitokoto.
    Hitokoto,
    /// Ignore a user.
    Ignore,
    /// Unignore a user.
    Unignore { user_id: OwnedUserId },
    /// Pixiv related commands.
    Pixiv {
        /// Either a numeric illust id, or a ranking category.
        #[arg(name = "MODE_OR_ILLUST_ID", default_value = "daily")]
        command: self::pixiv::PixivCommand,
    },
    /// Bot management commands.
    ///
    /// While help are shown, these commands only have effects if invoked by a admin user.
    #[command(subcommand)]
    Bot(self::bot::BotCommand),
    /// Nixpkgs command.
    Nixpkgs {
        pr_number: i32,
        what: Option<self::nixpkgs::NixpkgsCommand>,
    },
    /// Delete a bot message.
    Delete,
    /// Send the room's ID.
    #[command(name = "room_id")]
    RoomId,
    /// Send the user's ID.
    #[command(name = "user_id")]
    UserId,
    /// (Admin only) Print info regarding joined rooms.
    Rooms,
    /// Send infomation of a BiliBili video.
    #[command(name = "bilibili")]
    BiliBili { id: String },
    /// Ger server infomation.
    Server {
        server_name: Option<OwnedServerName>,
    },
    /// Ger all servers' infomation in a room.
    Versions,
    /// Creates a attention on a user.
    At { user_id: OwnedUserId },
}

pub mod profile {
    #[derive(PartialEq, Eq, PartialOrd, Ord, Clone, Copy, Debug, Hash, clap::ValueEnum)]
    pub enum Category {
        Name,
        Avatar,
    }

    #[derive(PartialEq, Eq, PartialOrd, Ord, Clone, Copy, Debug, Hash, clap::ValueEnum)]
    pub enum ResponseType {
        Current,
        History,
    }
}

pub mod pixiv {
    #[derive(Clone, Copy, Debug)]
    pub enum PixivCommand {
        Ranking(RankingMode),
        Illust(i32),
    }

    impl Default for PixivCommand {
        fn default() -> Self {
            Self::Ranking(RankingMode::Daily)
        }
    }

    impl clap::builder::ValueParserFactory for PixivCommand {
        type Parser = PixivCommandParser;

        fn value_parser() -> Self::Parser {
            PixivCommandParser
        }
    }

    #[doc(hidden)]
    #[derive(Copy, Clone)]
    pub struct PixivCommandParser;

    impl clap::builder::TypedValueParser for PixivCommandParser {
        type Value = PixivCommand;

        fn parse_ref(
            &self,
            cmd: &clap::Command,
            arg: Option<&clap::Arg>,
            value: &std::ffi::OsStr,
        ) -> Result<Self::Value, clap::Error> {
            let ranking_parser = clap::value_parser!(RankingMode);
            if let Ok(ranking) = ranking_parser.parse_ref(cmd, arg, value) {
                return Ok(PixivCommand::Ranking(ranking));
            }

            let illust_id_parser = clap::value_parser!(i32);
            if let Ok(illust_id) = illust_id_parser.parse_ref(cmd, arg, value) {
                return Ok(PixivCommand::Illust(illust_id));
            }

            Err(clap::Error::new(clap::error::ErrorKind::InvalidValue))
        }

        fn possible_values(
            &self,
        ) -> Option<Box<dyn Iterator<Item = clap::builder::PossibleValue> + '_>> {
            let inner_parser = clap::value_parser!(RankingMode);
            #[allow(clippy::needless_collect)] // Erasing a lifetime
            inner_parser.possible_values().map(|ps| {
                let ps = ps.collect::<Vec<_>>();
                let ps: Box<dyn Iterator<Item = clap::builder::PossibleValue> + '_> =
                    Box::new(ps.into_iter());
                ps
            })
        }
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq, Default, clap::ValueEnum)]
    pub enum RankingMode {
        #[default]
        Daily,
        Weekly,
        Monthly,
        Rookie,
        Original,
        Male,
        Female,
        DailyR18,
        WeeklyR18,
        MaleR18,
        FemaleR18,
        R18G,
    }

    impl From<RankingMode> for pixiv_ajax_api::ranking::RankingMode {
        fn from(value: RankingMode) -> Self {
            match value {
                RankingMode::Daily => Self::Daily,
                RankingMode::Weekly => Self::Weekly,
                RankingMode::Monthly => Self::Monthly,
                RankingMode::Rookie => Self::Rookie,
                RankingMode::Original => Self::Original,
                RankingMode::Male => Self::Male,
                RankingMode::Female => Self::Female,
                RankingMode::DailyR18 => Self::DailyR18,
                RankingMode::WeeklyR18 => Self::WeeklyR18,
                RankingMode::MaleR18 => Self::MaleR18,
                RankingMode::FemaleR18 => Self::FemaleR18,
                RankingMode::R18G => Self::R18G,
            }
        }
    }
}

pub mod bot {
    #[derive(PartialEq, Eq, PartialOrd, Ord, Clone, Debug, Hash, clap::Subcommand)]
    pub enum BotCommand {
        // Set the bot's avatar.
        //
        // You need to reply to an image message to set the avatar.
        SetAvatar,
        // Set the bot's display name.
        SetDisplayName {
            display_name: String,
        },
        // Set the bot's MSC4426 status.
        SetStatus {
            text: Option<String>,
            emoji: Option<String>,
        },
    }
}

pub mod nixpkgs {
    #[derive(PartialEq, Eq, PartialOrd, Ord, Clone, Debug, Hash, clap::ValueEnum)]
    pub enum NixpkgsCommand {
        Track,
    }
}
