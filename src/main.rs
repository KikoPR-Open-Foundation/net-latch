#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod client;
mod config;
mod server;

use std::backtrace;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use client::homepage::HomePageProperties;
use client::route::{Page, render_navbar};
use client::wifipage::NetworkProperties;
use eframe::egui;
use eframe::wgpu::StorageTextureAccess::Atomic;

use crate::server::home::trigger_wifi_scan;




fn main() -> eframe::Result {

    // create a new wgpu setup
    // in this function , we are restricting our app to use the primary backend list of our gpu
    // the primary backend of our gpu will be the one that is most performant for our app
    // opengl is not supported in our system or it might be corrupted
    // therefore , we pivot our eframe library to find a whitelist of our driver gpu
    let mut wgpu_setup = 
    eframe::egui_wgpu::WgpuSetupCreateNew::without_display_handle();
    wgpu_setup.instance_descriptor.backends = eframe::wgpu::Backends::from_env().unwrap_or(eframe::wgpu::Backends::PRIMARY);
    let is_visible = Arc::new(AtomicBool::new(true));
    let background_mode = Arc::new(AtomicBool::new(true));

    std::thread::spawn(|| {
        loop {
            trigger_wifi_scan();
            std::thread::sleep(std::time::Duration::from_secs(30));
        }
    });

    let options = eframe::NativeOptions {
        
        viewport: egui::ViewportBuilder::default().with_inner_size([700.0 , 500.0]),
        wgpu_options: eframe::egui_wgpu::WgpuConfiguration{
            wgpu_setup: eframe::egui_wgpu::WgpuSetup::CreateNew(wgpu_setup),
            ..Default::default()
        },
        ..Default::default()
    };


    // start the auto switch value with a false default value during app boot
    let auto_switch = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(true));
    let failover_state = server::wifi::new_failover_state();
    server::wifi::start_auto_failover(auto_switch.clone(), failover_state.clone());

    eframe::run_native(
        "Net-Latch",
        options,
        Box::new(move |cc| {
            config::font::configure_font(&cc.egui_ctx);
            server::wifi::attach_egui_ctx(&failover_state, cc.egui_ctx.clone());
            config::hotkey::start_global_hotkey(cc.egui_ctx.clone(), is_visible.clone() , background_mode.clone());
            // load the whitelist toml file on cold start
            let app = MyApp {
                whitelist: config::whitelist::load_whitelist(),
                is_visible,
                background_mode: background_mode.clone(),
                homepage: HomePageProperties {
                    background_mode,
                    ..Default::default()
                },
                wifipage: NetworkProperties {
                    auto_failover: auto_switch,
                    failover_state,
                    ..Default::default()
                },
                ..Default::default()
            };
            Ok(Box::new(app))
        }),
    )


}


#[derive(Default)]
struct MyApp {
    current_page: Page,
    whitelist: Vec<String>,
    homepage: HomePageProperties,
    wifipage: NetworkProperties,
    is_visible: Arc<AtomicBool>,
    background_mode: Arc<AtomicBool>,
    allow_quit: bool,
}




// function to update the ui of the app during runtime
// this function is called every time the app is updated
impl eframe::App for MyApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {

        // detects if the exact frame the user clicks the X button
        // if the allow quit is false , we will hide the app
        // it will run in background
        // store the latest value (hide or shown) on app visibility
        if ui.ctx().input(|i| i.viewport().close_requested()) && !self.allow_quit && self.background_mode.load(std::sync::atomic::Ordering::Relaxed){
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::CancelClose);
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Visible(false));
            self.is_visible.store(false, std::sync::atomic::Ordering::Relaxed);
        }

        egui::Frame::NONE.fill(egui::Color32::WHITE).show (ui, |ui| {
            ui.set_min_size(egui::vec2(700.0, 500.0));
            
            // call the render navbar function on each app start
            render_navbar(ui, &mut self.current_page);
            
            // match on the current page to render the appropriate page , from enum to struct
            match self.current_page{
                Page::Home => {self.homepage.home_page_ui(ui , &mut self.whitelist , &mut self.allow_quit)}
                Page::WifiWhitelistPage => self.wifipage.wifi_page(ui, &mut self.whitelist),
            }
        });
    }
}



