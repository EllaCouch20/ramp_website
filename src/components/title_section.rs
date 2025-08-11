use pelican_ui::events::OnEvent;
use pelican_ui::drawable::{Drawable, Component, Align};
use pelican_ui::layout::{Area, SizeRequest, Layout};
use pelican_ui::{Context, Component};

use pelican_ui_std::{
    TextStyle, Row,
    Padding, Size,
    Offset, Column, Stack,
    ExpandableText,
    Button, ButtonSize, 
    ButtonWidth, ButtonStyle,
    ButtonState, ExpandableImage,
    Rectangle,
};

#[derive(Debug, Component)]
pub struct TitleSection(Column, LandingPageTitle, LandingPageCTA);
impl OnEvent for TitleSection {}

impl TitleSection {
    pub fn new(
        ctx: &mut Context, 
        image: ExpandableImage, 
        text: Option<&str>, 
        cta1: (&str, impl FnMut(&mut Context) + 'static),
        cta2: (&str, impl FnMut(&mut Context) + 'static)
    ) -> Self {
        TitleSection (
            Column::new(48.0, Offset::Center, Size::fill(), Padding::new(48.0)),
            LandingPageTitle::new(ctx, image, text),
            LandingPageCTA::new(ctx, cta1, cta2)
        )
    }
}

#[derive(Debug, Component)]
pub struct LandingPageTitle(Column, ExpandableImage, Option<ExpandableText>);
impl OnEvent for LandingPageTitle {}

impl LandingPageTitle {
    pub fn new(
        ctx: &mut Context, 
        image: ExpandableImage, 
        text: Option<&str>,
    ) -> Self {
        let text_size = ctx.theme.fonts.size.h2;
        LandingPageTitle (
            Column::new(48.0, Offset::Center, Size::fill(), Padding::default()),
            image,
            text.map(|t| ExpandableText::new(ctx, t, TextStyle::Heading, text_size, Align::Center, None)),
        )
    }
}

#[derive(Debug, Component)]
pub struct LandingPageCTA(Row, Button, Button);
impl OnEvent for LandingPageCTA {}

impl LandingPageCTA {
    pub fn new(
        ctx: &mut Context, 
        cta1: (&str, impl FnMut(&mut Context) + 'static),
        cta2: (&str, impl FnMut(&mut Context) + 'static)
    ) -> Self {
        LandingPageCTA(
            Row::center(24.0), 
            CTAButtons::secondary(ctx, cta1.0, cta1.1), 
            CTAButtons::primary(ctx, cta2.0, cta2.1)
        )
    }
}

pub struct CTAButtons;
impl CTAButtons {
    pub fn primary(ctx: &mut Context, label: &str, on_click: impl FnMut(&mut Context) + 'static) -> Button {
        Button::new(
            ctx,
            None,
            None,
            Some(label),
            None,
            ButtonSize::Large,
            ButtonWidth::Hug,
            ButtonStyle::Primary,
            ButtonState::Default,
            Offset::Center,
            on_click,
            None
        )
    }
    pub fn secondary(ctx: &mut Context, label: &str, on_click: impl FnMut(&mut Context) + 'static) -> Button {
        Button::new(
            ctx,
            None,
            None,
            Some(label),
            None,
            ButtonSize::Large,
            ButtonWidth::Hug,
            ButtonStyle::Secondary,
            ButtonState::Default,
            Offset::Center,
            on_click,
            None
        )
    }
}

#[derive(Debug, Component)]
pub struct SectionDivider(Stack, Rectangle);
impl OnEvent for SectionDivider {}
impl SectionDivider {
    pub fn new(ctx: &mut Context) -> Self {
        let color = ctx.theme.colors.outline.primary;
        SectionDivider (
            Stack(Offset::Center, Offset::Center, Size::fill(), Size::Static(2.0), Padding::default()), 
            Rectangle::new(color)
        )
    }
}