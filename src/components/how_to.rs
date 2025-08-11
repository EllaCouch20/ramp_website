use pelican_ui::events::OnEvent;
use pelican_ui::drawable::{Drawable, Component, Align, Image};
use pelican_ui::layout::{Area, SizeRequest, Layout};
use pelican_ui::{resources, Context, Component};

use pelican_ui_std::{
    TextStyle, Row, Padding, Size,
    Offset, Column, Stack,
    ExpandableText, Wrap,
    Button, Bin, Brand,
};

use super::CTAButtons;

#[derive(Debug, Component)]
pub struct HowTo(Column, Image, ExpandableText, ExpandableText, Button);
impl OnEvent for HowTo {}

impl HowTo {
    pub fn new(
        ctx: &mut Context, 
        image: resources::Image,
        title: &str,
        subtitle: &str,
        on_click: impl FnMut(&mut Context) + 'static,
    ) -> Self {
        let font_size = ctx.theme.fonts.size;
        HowTo (
            Column::new(12.0, Offset::Start, Size::Fit, Padding::new(24.0)),
            Brand::new(image, (280.0, 180.0)),
            ExpandableText::new(ctx, title, TextStyle::Heading, font_size.h4, Align::Left, None),
            ExpandableText::new(ctx, subtitle, TextStyle::Primary, font_size.md, Align::Left, None),
            Button::secondary(ctx, None, "Learn now.", None, on_click, None)
        )
    }
}

#[derive(Debug, Component)]
pub struct HowToGroup(Wrap, Vec<HowTo>);
impl OnEvent for HowToGroup {}

impl HowToGroup {
    pub fn new(sections: Vec<HowTo>) -> Self {
        HowToGroup(Wrap::new(48.0, 48.0), sections)
    }
}