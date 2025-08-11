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

use crate::{TitleSection, InfoSection, SectionDivider, HowToGroup, HowTo, CodeSection};

#[derive(Debug, Component)]
pub struct CreateYourFirstApp(Stack, Page);
impl OnEvent for CreateYourFirstApp {}

impl AppPage for CreateYourFirstApp {
    fn has_nav(&self) -> bool { false }
    fn navigate(self: Box<Self>, _ctx: &mut Context, _index: usize) -> Result<Box<dyn AppPage>, Box<dyn AppPage>> { Ok(self) }
}

impl CreateYourFirstApp {
    pub fn new(ctx: &mut Context) -> Self {
        let image = ctx.theme.brand.illustrations.get("pelican4").unwrap(); 
        let image = Brand::new(image, (380.0, 290.0));
        let section1 = InfoSection::new(ctx, image.clone(), 
            "How to set up your first app.", "This guide will help you get your first app running using RAMP.",
            "You will build: A minimal app that opens a window and renders your first UI.", 
            "If you’re in a hurry, download this starter template.",
            |ctx: &mut Context| println!("Navigate."), false
        );
        let code1 = CodeSection::new(ctx, 
            "Step 1: Create A New Project",
            "Head to your terminal, and run these commands:",
            "cargo new my_first_app\ncd my_first_app", 
        );
        let code2 = CodeSection::new(ctx, 
            "Step 2: Add Dependencies",
            "Open the Cargo.toml file and add this code:",
            "[dependencies]
pelican_ui = {path = \"../pelican_ui\" }
pelican_ui_std = { path = \"../pelican_ui_std\" }

[target.'cfg(not(target_arch = \"wasm32\"))'.dependencies]
tokio = { version = \"1.43.0\", features = [\"rt-multi-thread\", \"sync\", \"time\", \"net\"] }

[lib]
name=\"main\"
crate-type=[\"staticlib\", \"cdylib\", \"rlib\"]", 
        );
        let code3 = CodeSection::new(ctx, 
            "Step 3: Add Files",
            "Your project will need both a main.rs and a lib.rs.
If one of them doesn't exist yet, go ahead and create it.

In your main.rs, add this code:",
            "fn main() {
    #[cfg(not(target_arch=\"wasm32\"))]
    {
        main::maverick_main()
    }
}", 
        );
        let code4 = CodeSection::new(ctx, 
            "Step 4: Add Imports",
            "Now we will add the required imports. At the top of your lib.rs add:",
            "use pelican_ui::{Context, Plugins, Plugin, maverick_start, start, Application, PelicanEngine, MaverickOS};
use pelican_ui::drawable::Drawable;
use pelican_ui_std::{Interface, PelicanHome};
use pelican_ui::runtime::{Services, ServiceList};
use std::collections::BTreeMap;", 
        );
        let code5 = CodeSection::new(ctx, 
            "Step 5: Create MyApp",
            "Next we will create the MyApp structure. The start point of your new app.

We will need to implement both Services and Plugins. Add this code to your lib.rs:",
            "pub struct MyApp;
impl Services for MyApp {
    fn services() -> ServiceList {ServiceList(BTreeMap::new())}
}

impl Plugins for MyApp {
    fn plugins(_ctx: &mut Context) -> Vec<Box<dyn Plugin>> {vec![]}
}", 
        );
        let code6 = CodeSection::new(ctx, 
            "Step 6: Implement Application",
            "Next, implement Application for MyApp.
This new function must return a Drawable, in this case the PelicanHome page.
An example page provided by the pelican_ui_std crate.",
            "impl Application for MyApp {
    async fn new(ctx: &mut Context) -> Box<dyn Drawable> {
        let home = PelicanHome::new(ctx);
        let interface = Interface::new(ctx, Box::new(home), None, None);
        Box::new(interface)
    }
}", 
        );
        let code7 = CodeSection::new(ctx, 
            "Step 7: Start App Macro",
            "Finally, add the start! macro to the end of your lib.rs, 
passing in the name of your application struct.",
            "start!(MyApp);", 
        );
        let code8 = CodeSection::new(ctx, 
            "Step 8: Run It",
            "Back in your terminal, to start the app on desktop, run:
Setup guide to run on iOS and Android coming soon...",
            "cargo run", 
        );

        let section2 = InfoSection::new(ctx, image, 
            "What's Next?", "This guide will help you create your first personalized screen.",
            "Try this tutorial next to expand your app!", 
            "Create your first screen.",
            |ctx: &mut Context| println!("Navigate."), false
        );
        
        let content = Content::new(Offset::Start, vec![
            Box::new(section1),
            Box::new(SectionDivider::new(ctx)),
            Box::new(code1),
            Box::new(code2),
            Box::new(code3),
            Box::new(code4),
            Box::new(code5),
            Box::new(code6),
            Box::new(code7),
            Box::new(code8),
            Box::new(SectionDivider::new(ctx)),
            Box::new(section2),
        ]);
        CreateYourFirstApp(Stack::default(), Page::new(None, content, None))
    }
}