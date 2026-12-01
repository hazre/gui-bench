//! The messages page: one card per message, with the avatar, the author, the time and the
//! wrapping body.

use blinc_app::prelude::*;
use blinc_layout::units::px;

use super::spec;

/// The feed of `count` message cards.
pub fn feed(count: usize) -> Div {
    let messages: Vec<(usize, spec::Message)> =
        spec::messages(count).into_iter().enumerate().collect();
    div()
        .w_full()
        .flex_col()
        .gap_px(spec::MESSAGE_GAP)
        .for_each(messages, |(i, _)| *i, |(_, m)| card(&m))
}

/// One message card.
fn card(message: &spec::Message) -> Div {
    div()
        .w_full()
        .class("card")
        .flex_row()
        .padding_y(px(spec::MESSAGE_PADDING.0))
        .padding_x(px(spec::MESSAGE_PADDING.1))
        .gap_px(12.0)
        .child(
            div()
                .w(spec::MESSAGE_AVATAR)
                .h(spec::MESSAGE_AVATAR)
                .rounded(spec::MESSAGE_AVATAR / 2.0)
                .items_center()
                .justify_center()
                .bg(Color::from_hex(message.avatar))
                .child(
                    text(message.initials.clone())
                        .size(13.0)
                        .weight(FontWeight::Bold)
                        .class("white"),
                ),
        )
        .child(
            div()
                .flex_1()
                .flex_col()
                .child(
                    div()
                        .flex_row()
                        .items_center()
                        .gap_px(8.0)
                        .child(
                            text(message.author.clone())
                                .size(spec::FONT_SIZE)
                                .weight(FontWeight::Bold)
                                .class("row-text")
                                .line_height(spec::MESSAGE_LINE / spec::FONT_SIZE),
                        )
                        .child(
                            text(message.time.clone())
                                .size(13.0)
                                .class("muted")
                                .line_height(spec::MESSAGE_LINE / 13.0),
                        ),
                )
                .child(
                    text(message.body.clone())
                        .size(spec::FONT_SIZE)
                        .class("row-text")
                        .line_height(spec::MESSAGE_LINE / spec::FONT_SIZE),
                ),
        )
}
