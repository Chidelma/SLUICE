use async_channel::Sender;
use ksni::menu::StandardItem;
use ksni::{Category, MenuItem, Status, ToolTip, Tray};
use sluice_ffi::{OverallKind, OverallView};

use crate::StateLook;
use crate::linux::{GtkText, TrayEvent};

#[derive(Debug)]
pub struct SluiceTray {
    sender: Sender<TrayEvent>,
    icon: &'static str,
    headline: String,
    attention: bool,
}

impl SluiceTray {
    const ID: &'static str = "com.chidelma.Sluice";

    #[must_use]
    pub fn new(sender: Sender<TrayEvent>) -> Self {
        Self {
            sender,
            icon: StateLook::overall_icon(OverallKind::Empty),
            headline: String::new(),
            attention: false,
        }
    }

    pub fn show(&mut self, overall: &OverallView) {
        self.icon = StateLook::overall_icon(overall.kind);
        self.headline.clone_from(&overall.headline);
        self.attention = overall.kind == OverallKind::NeedsAttention;
    }

    const fn status_for(attention: bool) -> Status {
        if attention {
            return Status::NeedsAttention;
        }
        Status::Active
    }

    fn send(&self, event: TrayEvent) {
        if let Err(error) = self.sender.send_blocking(event) {
            eprintln!("Sluice could not pass a tray event to the window: {error}");
        }
    }

    fn menu_item(label: &str, event: TrayEvent) -> MenuItem<Self> {
        StandardItem {
            label: label.to_owned(),
            activate: Box::new(move |tray: &mut Self| tray.send(event)),
            ..StandardItem::default()
        }
        .into()
    }
}

impl Tray for SluiceTray {
    fn id(&self) -> String {
        Self::ID.to_owned()
    }

    fn title(&self) -> String {
        GtkText::APP_NAME.to_owned()
    }

    fn category(&self) -> Category {
        Category::ApplicationStatus
    }

    fn icon_name(&self) -> String {
        self.icon.to_owned()
    }

    fn status(&self) -> Status {
        Self::status_for(self.attention)
    }

    fn tool_tip(&self) -> ToolTip {
        ToolTip {
            title: GtkText::APP_NAME.to_owned(),
            description: self.headline.clone(),
            ..ToolTip::default()
        }
    }

    fn activate(&mut self, _x: i32, _y: i32) {
        self.send(TrayEvent::Toggle);
    }

    fn menu(&self) -> Vec<MenuItem<Self>> {
        vec![
            Self::menu_item(GtkText::OPEN, TrayEvent::Show),
            Self::menu_item(GtkText::SYNC_ALL, TrayEvent::SyncAll),
            MenuItem::Separator,
            Self::menu_item(GtkText::QUIT, TrayEvent::Quit),
        ]
    }
}
