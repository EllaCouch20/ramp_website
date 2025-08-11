use pelican_ui::events::OnEvent;
use pelican_ui::drawable::{Drawable, Component, Align, Image};
use pelican_ui::layout::{Area, SizeRequest, Layout};
use pelican_ui::{resources, Context, Component};

use pelican_ui_std::{
    TextStyle, Row, Padding, Size,
    Offset, Column, Stack,
    ExpandableText, Wrap,
    Button, Bin, Brand,
    RoundedRectangle
};

use super::CTAButtons;

#[derive(Debug, Component)]
pub struct CodeSection(Column, ExpandableText, ExpandableText, Code);
impl OnEvent for CodeSection {}

impl CodeSection {
    pub fn new(
        ctx: &mut Context,
        title: &str,
        subtitle: &str,
        code: &str,
    ) -> Self {
        let font_size = ctx.theme.fonts.size;
        CodeSection (
            Column::new(12.0, Offset::Start, Size::Fit, Padding::new(24.0)),
            ExpandableText::new(ctx, title, TextStyle::Heading, font_size.h4, Align::Left, None),
            ExpandableText::new(ctx, subtitle, TextStyle::Primary, font_size.md, Align::Left, None),
            Code::new(ctx, code),
        )
    }
}

#[derive(Debug, Component)]
pub struct Code(Stack, RoundedRectangle, CodeContent);
impl OnEvent for Code {}

impl Code {
    pub fn new(ctx: &mut Context, code: &str) -> Self {
        let color = ctx.theme.colors.background.secondary;
        let text_size = ctx.theme.fonts.size.lg;
        let height = Size::custom(move |heights: Vec<(f32, f32)>| (heights[1].0, heights[1].1));
        Code(
            Stack(Offset::Center, Offset::Center, Size::fill(), height, Padding::default()),
            RoundedRectangle::new(0.0, 24.0, color),
            CodeContent::new(ctx, code)
        )
    }
}

#[derive(Debug, Component)]
pub struct CodeContent(Row, Button, ExpandableText);
impl OnEvent for CodeContent {}

impl CodeContent {
    pub fn new(ctx: &mut Context, code: &str) -> Self {
        let color = ctx.theme.colors.background.secondary;
        let text_size = ctx.theme.fonts.size.lg;
        CodeContent(Row::new(24.0, Offset::Start, Size::Fit, Padding::new(24.0)), 
            Button::secondary(ctx, Some("copy"), "Copy", None, |ctx: &mut Context| {}, None),
            ExpandableText::new(ctx, code, TextStyle::Primary, text_size, Align::Left, None)
        )
    }
}