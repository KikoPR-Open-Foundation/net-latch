use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

use eframe::egui;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    MOD_ALT,MOD_NOREPEAT,RegisterHotKey,UnregisterHotKey
};


use windows::Win32::UI::WindowsAndMessaging::{
    GetMessageW,
    MSG,
    WM_HOTKEY
};

// init the hotkey id with an integer of 32 bit , with a value of 1
const HOTKEY_ID: i32 = 1;


// functin to start a global hotkey to open the application
pub fn start_global_hotkey(ctx: egui::Context, is_visible: Arc<AtomicBool>, background_mode: Arc<AtomicBool>){
    std::thread::spawn(move || unsafe {

        if RegisterHotKey(None, HOTKEY_ID, MOD_ALT | MOD_NOREPEAT , u32::from(b'W')).is_err() {
            println!("Failed to register ALT+W (another app may be using it");
            return;
        }

        // make a mutable variable to store message on the keyboard
        let mut msg = MSG::default();


        // block at 0% CPU until windows sends a hotkey press
        while GetMessageW(&mut msg, None, 0, 0).as_bool(){

            if msg.message == WM_HOTKEY && msg.wParam.0 as i32 == HOTKEY_ID {

                if !background_mode.load(Ordering::Relaxed){
                    continue;
                }

                
                // if the app is visible, hide it , by using the existing alt + w command to close it , 
                // this is a sequence , it will work at the other way around too
                let show_next = !is_visible.load(Ordering::Relaxed);

                // store the latest value in memory 
                is_visible.store(show_next, Ordering::Relaxed);
                
                // if its true, make the app visible and maximum the frame 
                if show_next{
                    ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
                    ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
                    ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                    
                // if its false, hide the app
                }else {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
                }

                
                ctx.request_repaint();
            }
        }

        let _ = UnregisterHotKey(None, HOTKEY_ID);
    });
}

