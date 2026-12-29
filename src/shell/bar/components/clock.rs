use std::time::Duration;

use chrono::{Local, Timelike};
use iced::{
    Alignment, Color, Element, Font, Length, Subscription,
    futures::SinkExt,
    widget::{column, row, text},
};

use crate::{
    services::Colors,
    widgets::{RippleButtonColors, ripple_button},
};

#[derive(Debug, Clone)]
pub enum Message {
    Tick,
}

pub struct Clock {
    hours: String,
    minutes: String,
    date: String,
}

impl Default for Clock {
    fn default() -> Self {
        let (hours, minutes, date) = Self::format_parts(Local::now());
        Self {
            hours,
            minutes,
            date,
        }
    }
}

impl Clock {
    fn format_parts(now: chrono::DateTime<Local>) -> (String, String, String) {
        (
            now.format("%H").to_string(),
            now.format("%M").to_string(),
            now.format("%b %-d").to_string(),
        )
    }

    pub fn update(
        &mut self,
        message: Message,
    ) {
        match message {
            Message::Tick => {
                let (hours, minutes, date) = Self::format_parts(Local::now());

                if hours != self.hours {
                    self.hours = hours;
                }
                if minutes != self.minutes {
                    self.minutes = minutes;
                }
                if date != self.date {
                    self.date = date;
                }
            }
        }
    }
    pub fn view(&self) -> Element<'_, Message> {
        let colors = Colors::get();
        let time_color: Color = colors.on_surface.into();
        let date_color: Color = colors.on_surface_variant.into();
        let font = Font::with_name("Readex Pro");

        let content = column![
            row![
                text(&self.hours)
                    .color(time_color)
                    .font(font)
                    .size(18)
                    .line_height(1.0),
                text(":")
                    .color(time_color)
                    .font(font)
                    .size(18)
                    .line_height(1.0),
                text(&self.minutes)
                    .color(time_color)
                    .font(font)
                    .size(18)
                    .line_height(1.0)
            ]
            .spacing(1),
            text(&self.date)
                .color(date_color)
                .font(font)
                .size(14)
                .line_height(1.0)
        ]
        .width(Length::Fill)
        .align_x(Alignment::Center);

        ripple_button(content)
            .width(Length::Shrink)
            .height(38.0)
            .padding([0.0, 14.0])
            .colors(RippleButtonColors {
                background: Some(colors.background.into()),
                background_hovered: Some(colors.surface_container_low.into()),
                ..Default::default()
            })
            .override_content_color(false)
            .into()
    }

    pub fn subscription(&self) -> Subscription<Message> {
        Subscription::run(|| {
            iced::stream::channel(1, async |mut output| {
                let mut last_minute = Local::now().minute();

                loop {
                    tokio::time::sleep(Duration::from_secs(1)).await;

                    let current_minute = Local::now().minute();
                    if current_minute != last_minute {
                        last_minute = current_minute;
                        let _ = output.send(Message::Tick).await;
                    }
                }
            })
        })
    }
}
