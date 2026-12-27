use super::{AudioHandler, MediaData, MediaSender, AUDIO_HOST};
use base::{config::keys::OPTION_VOICE_CALL_OUTPUT, message_proto::AudioFormat};
use cpal::{
    traits::{DeviceTrait, HostTrait},
    Device,
};
use hbb_common::{config::Config, log};
use std::{cell::RefCell, sync::mpsc};

thread_local! {
    // Playback recovery replaces the whole `AudioHandler`, always on its own audio thread,
    // so the selection lives with the thread. Outgoing sessions never set it.
    static SELECTED_OUTPUT: RefCell<String> = Default::default();
}

fn find_by_name<T>(
    devices: impl IntoIterator<Item = T>,
    selected: &str,
    name: impl Fn(&T) -> Option<String>,
) -> Option<T> {
    devices
        .into_iter()
        .find(|device| name(device).as_deref() == Some(selected))
}

/// The device chosen for received voice, `None` when playback must use the system default.
pub(super) fn selected_device() -> Option<Device> {
    let selected = SELECTED_OUTPUT.with(|output| output.borrow().clone());
    if selected.is_empty() {
        return None;
    }
    let device = match AUDIO_HOST.output_devices() {
        Ok(devices) => find_by_name(devices, &selected, |device| device.name().ok()),
        Err(error) => {
            log::error!("Failed to list audio output devices: {error}");
            None
        }
    };
    if device.is_none() {
        log::warn!("Voice call output \"{selected}\" not found; using the default output device");
    }
    device
}

/// Returns whether the selection differs from the one this thread was using.
fn update_selection(selected: String) -> bool {
    SELECTED_OUTPUT.with(|output| output.replace(selected.clone()) != selected)
}

/// Like [`super::start_audio_thread`], for the voice received by the controlled side.
pub fn start_voice_call_audio_thread() -> MediaSender {
    let (audio_sender, audio_receiver) = mpsc::channel::<MediaData>();
    std::thread::spawn(move || {
        let mut audio_handler = AudioHandler::default();
        let mut format: Option<AudioFormat> = None;
        while let Ok(data) = audio_handler.receive_audio(&audio_receiver) {
            let changed = update_selection(Config::get_option(OPTION_VOICE_CALL_OUTPUT));
            match data {
                MediaData::AudioFrame(frame) => {
                    if changed {
                        if let Some(format) = format.clone() {
                            log::info!("Voice call output changed");
                            audio_handler.handle_format(format);
                        }
                    }
                    audio_handler.handle_frame(*frame);
                }
                MediaData::AudioFormat(new_format) => {
                    format = Some(new_format.clone());
                    audio_handler.handle_format(new_format);
                }
                _ => {}
            }
        }
        log::info!("Voice call audio loop exits");
    });
    audio_sender
}

pub fn output_names() -> Vec<String> {
    // Same as `get_sound_inputs`: keep WASAPI's COM initialization off the calling thread.
    std::thread::spawn(|| match AUDIO_HOST.output_devices() {
        Ok(devices) => devices.filter_map(|device| device.name().ok()).collect(),
        Err(error) => {
            log::error!("Failed to list audio output devices: {error}");
            Vec::new()
        }
    })
    .join()
    .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::{find_by_name, update_selection};

    const SPEAKERS: &str = "Speakers";
    const VIRTUAL_CABLE: &str = "CABLE Input (VB-Audio Virtual Cable)";

    #[test]
    fn selects_only_the_named_output() {
        let find = |selected| {
            find_by_name([SPEAKERS, VIRTUAL_CABLE], selected, |name| {
                Some(name.to_string())
            })
        };
        assert_eq!(find(VIRTUAL_CABLE), Some(VIRTUAL_CABLE));
        assert_eq!(find("Unplugged headset"), None);
    }

    #[test]
    fn changing_the_output_is_reported_once() {
        assert!(!update_selection(String::new()));
        assert!(update_selection(VIRTUAL_CABLE.to_owned()));
        assert!(!update_selection(VIRTUAL_CABLE.to_owned()));
        assert!(update_selection(String::new()));
    }
}
