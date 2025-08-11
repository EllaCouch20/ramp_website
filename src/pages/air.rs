use pelican_ui::events::OnEvent;
use pelican_ui::drawable::{Drawable, Component};
use pelican_ui::layout::{Area, SizeRequest, Layout};
use pelican_ui::{Context, Component};

use pelican_ui_std::{
    Stack, Content, Page,
    Offset, Brand, AppPage,
    ExpandableImage
};

use crate::{TitleSection, InfoSection, SectionDivider};

#[derive(Debug, Component)]
pub struct AIRHome(Stack, Page);
impl OnEvent for AIRHome {}

impl AppPage for AIRHome {
    fn has_nav(&self) -> bool { false }
    fn navigate(self: Box<Self>, _ctx: &mut Context, _index: usize) -> Result<Box<dyn AppPage>, Box<dyn AppPage>> { Ok(self) }
}


impl AIRHome {
    pub fn new(ctx: &mut Context) -> Self {        
        let white = ctx.theme.colors.shades.white;
        let air = ctx.theme.colors.illustration.colors.get("air").unwrap();
        ctx.theme.colors.button.secondary_default.outline = white;
        ctx.theme.colors.button.secondary_default.label = white;
        ctx.theme.colors.button.secondary_hover.outline = white;
        ctx.theme.colors.button.secondary_hover.label = white;
        ctx.theme.colors.text.heading = *air;

        let air_title = ctx.theme.brand.illustrations.get("air_title").unwrap();
        let air1 = ctx.theme.brand.illustrations.get("air1").unwrap();
        let air2 = ctx.theme.brand.illustrations.get("air2").unwrap();
        let air3 = ctx.theme.brand.illustrations.get("air3").unwrap();
        let air_logo = ctx.theme.brand.illustrations.get("air_logo").unwrap();

        let air1 = Brand::new(air1, (260.0, 260.0));
        let air2 = Brand::new(air2, (260.0, 260.0));
        let air3 = Brand::new(air3, (260.0, 260.0));
        let air_logo = Brand::new(air_logo, (230.0, 120.0));
        
        let title_img = ExpandableImage::new(air_title, (1016.0, 348.0));

        let title = TitleSection::new(ctx, title_img, 
            None, 
            ("Visit our GitHub.", |ctx: &mut Context| {println!("Navigate To GitHub.")}),
            ("Learn more now.", |ctx: &mut Context| {println!("Navigate To Playground.")})
        );
        let section1 = InfoSection::new(ctx, air_logo, 
            "AIR", "Anonymous. Isolated. Redundant.",
            "AIR Servers allow users to store their data in the cloud, hosted by multiple companies. This duplication ensures that if any one company deletes data, it is still preserved elsewhere and will not be lost. AIR Servers are designed to maintain user privacy, so companies cannot see who is storing data or accessing it.", 
            "Store data safely.",
            |ctx: &mut Context| println!("Navigate."), false
        );
        let section2 = InfoSection::new(ctx, air3, 
            "Privacy-Powered Incentives", "Encrypted, anonymous, and rewarding.",
            "Companies that host an AIR Server receive a small payment in Bitcoin for storing a file. They cannot determine how files are related or who is reading or writing them, ensuring a high level of confidentiality and security for users.", 
            "Check out our GitHub.",
            |ctx: &mut Context| println!("Navigate."), true
        );
        let section3 = InfoSection::new(ctx, air2, 
            "Your Data. Your Terms.", "No corporate eyes. No maintenance headaches.",
            "Before AIR Servers, you had two main choices for data storage: you could use a company like Dropbox, which meant giving them access to your personal information, or you could set up a home server, requiring a significant upfront investment and technical knowledge, along with hours of maintenance each year.

For the first time, AIR Servers enable ordinary people to access their files on their phones or laptops without having to give up excessive personal information to a corporation.", 
            "Keep it private.",
            |ctx: &mut Context| println!("Navigate."), false
        );
        let section4 = InfoSection::new(ctx, air1, 
            "As Secure as Local Storage", "Private as your own hard drive.",
            "When using applications, you could store data locally on your laptop, like with Microsoft Word, or in a company’s database, like Google Docs. However, storing data in a company's database allowed them to read every word you wrote, including your private thoughts.

An AIR Server makes cloud storage as safe and private as your phone or laptop’s internal hard drive.", 
            "Store now.",
            |ctx: &mut Context| println!("Navigate."), true
        );
        
        let content = Content::new(Offset::Start, vec![
            Box::new(title), 
            Box::new(SectionDivider::new(ctx)), 
            Box::new(section1), 
            Box::new(SectionDivider::new(ctx)), 
            Box::new(section2),
            Box::new(SectionDivider::new(ctx)), 
            Box::new(section3),
            Box::new(SectionDivider::new(ctx)), 
            Box::new(section4),
        ]);
        AIRHome(Stack::default(), Page::new(None, content, None))
    }
}