use pelican_ui::events::OnEvent;
use pelican_ui::drawable::{Drawable, Component};
use pelican_ui::layout::{Area, SizeRequest, Layout};
use pelican_ui::{Context, Component};

use pelican_ui_std::{
    Stack, Content, Page,
    Offset, Brand, AppPage,
    ExpandableImage,
    NavigateEvent,
};

use crate::{TitleSection, InfoSection, SectionDivider, HowToGroup, HowTo};

#[derive(Debug, Component)]
pub struct Documentation(Stack, Page);
impl OnEvent for Documentation {}

impl AppPage for Documentation {
    fn has_nav(&self) -> bool { false }
    fn navigate(self: Box<Self>, ctx: &mut Context, index: usize) -> Result<Box<dyn AppPage>, Box<dyn AppPage>> { 
        match index {
            0 => Ok(Box::new(CreateYourFirstApp::new(ctx))),
            _ => Err(self)
        }
    }
}

mod how_tos;
use how_tos::*;

impl Documentation {
    pub fn new(ctx: &mut Context) -> Self {
        let white = ctx.theme.colors.shades.white;
        ctx.theme.colors.text.heading = white;
        ctx.theme.colors.button.secondary_default.outline = white;
        ctx.theme.colors.button.secondary_default.label = white;
        ctx.theme.colors.button.secondary_hover.outline = white;
        ctx.theme.colors.button.secondary_hover.label = white;

        let image = ctx.theme.brand.illustrations.get("pelican4").unwrap();        
        let a = HowTo::new(
            ctx, image.clone(), "Create Your First Project.", 
            "This guide will help you get your first app running using RAMP.", 
            |ctx: &mut Context| ctx.trigger_event(NavigateEvent(0))
        );
        let b = HowTo::new(
            ctx, image.clone(), "Create Your First Page.", 
            "This guide will help you create your first personalized screen.", 
            |ctx: &mut Context| ctx.trigger_event(NavigateEvent(1))
        );
        let c = HowTo::new(
            ctx, image, "Setting Your App's Theme.", 
            "Learn how to customize the look and feel of your application.", 
            |ctx: &mut Context| ctx.trigger_event(NavigateEvent(2))
        );

        let sections = HowToGroup::new(vec![a,b,c]);
        
        let content = Content::new(Offset::Start, vec![Box::new(sections)]);
        Documentation(Stack::default(), Page::new(None, content, None))
    }
}