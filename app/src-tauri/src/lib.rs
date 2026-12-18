mod dsp;
mod engine;
mod midi;
mod native;
#[cfg(windows)]
mod asio;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
  let mut b = tauri::Builder::default()
    .manage(engine::EngineState::default())
    .manage(native::FileRec::default());
  #[cfg(desktop)]
  { b = b.manage(midi::MidiState::default()); }
  // Android: MIDI through the phone's own MIDI service (MidiPlugin.kt)
  #[cfg(target_os = "android")]
  {
    b = b.plugin(
      tauri::plugin::Builder::<tauri::Wry, ()>::new("rtmidi")
        .setup(|app, api| {
          use tauri::Manager;
          let h = api.register_android_plugin("app.rifftrader.jam", "MidiPlugin")?;
          app.manage(midi::MidiState(h));
          Ok(())
        })
        .build(),
    );
  }
  b.setup(|app| {
      if cfg!(debug_assertions) {
        app.handle().plugin(
          tauri_plugin_log::Builder::default()
            .level(log::LevelFilter::Info)
            .build(),
        )?;
      }
      // updates on the desktop: check, download, install and restart (the page asks)
      #[cfg(desktop)]
      {
        app.handle().plugin(tauri_plugin_updater::Builder::new().build())?;
        app.handle().plugin(tauri_plugin_process::init())?;
        app.handle().plugin(tauri_plugin_dialog::init())?;
      }
      Ok(())
    })
    .invoke_handler(tauri::generate_handler![
      native::eng_devices, native::eng_start, native::eng_stop, native::eng_status, native::eng_play, native::eng_params,
      native::eng_cut, native::eng_stop_all, native::eng_bank, native::eng_loop_buf, native::eng_loop_cut, native::eng_panel, native::eng_rec_start, native::eng_rec_stop,
      native::rec_default_dir, native::rec_open, native::rec_write, native::rec_close, native::pick_folder,
      midi::midi_ports, midi::midi_out_open, midi::midi_out_send, midi::midi_in_listen, midi::midi_in_poll
    ])
    .run(tauri::generate_context!())
    .expect("error while building tauri application");
}
