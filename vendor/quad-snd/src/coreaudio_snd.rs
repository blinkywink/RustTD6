use crate::PlaySoundParams;

use std::sync::mpsc;

pub use crate::mixer::Playback;

#[path = "coreaudio/coreaudio.rs"]
mod coreaudio;

// bindgen lost some defines from coreaudio.rs
const _saudio_kAudioFormatLinearPCM: u32 = 1819304813; //'lpcm';
const _saudio_kLinearPCMFormatFlagIsFloat: u32 = 1 << 0;
const _saudio_kAudioFormatFlagIsPacked: u32 = 1 << 3;

use coreaudio::*;

mod consts {
    pub const DEVICE: &'static str = "default\0";
    pub const RATE: u32 = 44100;
    pub const CHANNELS: u32 = 2;
    pub const BUFFER_FRAMES: u32 = 4096;
}

pub struct AudioContext {
    pub(crate) mixer_ctrl: crate::mixer::MixerControl,
}

unsafe extern "C" fn saudio_coreaudio_callback(
    user_data: *mut ::std::os::raw::c_void,
    queue: _saudio_AudioQueueRef,
    buffer: _saudio_AudioQueueBufferRef,
) {
    let mut mixer = &mut *(user_data as *mut crate::mixer::Mixer);

    let num_frames = (*buffer).mAudioDataByteSize / (2 * 4);
    let buf =
        std::slice::from_raw_parts_mut((*buffer).mAudioData as *mut f32, num_frames as usize * 2);

    mixer.fill_audio_buffer(buf, num_frames as _);

    AudioQueueEnqueueBuffer(queue, buffer, 0, std::ptr::null_mut());
}

impl AudioContext {
    pub fn new() -> AudioContext {
        use crate::mixer::{self, Mixer};

        let (mixer_builder, mixer_ctrl) = Mixer::new();
        let mixer = Box::new(mixer_builder.build());

        unsafe {
            let fmt = _saudio_AudioStreamBasicDescription {
                mSampleRate: consts::RATE as f64,
                mFormatID: _saudio_kAudioFormatLinearPCM,
                mFormatFlags: _saudio_kLinearPCMFormatFlagIsFloat
                    | _saudio_kAudioFormatFlagIsPacked,
                mFramesPerPacket: 1,
                mChannelsPerFrame: consts::CHANNELS,
                mBytesPerFrame: 4 * consts::CHANNELS,
                mBytesPerPacket: 4 * consts::CHANNELS,
                mBitsPerChannel: 32,
                mReserved: 0,
            };
            // (rrbtd6) An output that can't start (no device, no audio session: a game opened over
            // SSH) doesn't stop the game: the mixer runs silently in real time instead, as on
            // Windows (wasapi_snd.rs). RRBTD6_NO_AUDIO_DEVICE: run as if there were none (testing).
            let mixer = Box::into_raw(mixer);
            let mut ca_audio_queue: _saudio_AudioQueueRef = std::ptr::null_mut();
            let started = std::env::var_os("RRBTD6_NO_AUDIO_DEVICE").is_none()
                && AudioQueueNewOutput(
                    &fmt,
                    Some(saudio_coreaudio_callback),
                    mixer as *mut _,
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                    0,
                    &mut ca_audio_queue,
                ) == 0
                && !ca_audio_queue.is_null()
                && (0..2).all(|_| {
                    // two audio buffers
                    let mut buf: _saudio_AudioQueueBufferRef = std::ptr::null_mut();
                    let buf_byte_size = consts::BUFFER_FRAMES * fmt.mBytesPerFrame;
                    if AudioQueueAllocateBuffer(ca_audio_queue, buf_byte_size, &mut buf) != 0 || buf.is_null() {
                        return false;
                    }
                    (*buf).mAudioDataByteSize = buf_byte_size;
                    std::ptr::write_bytes((*buf).mAudioData as *mut u8, 0, (*buf).mAudioDataByteSize as usize);
                    AudioQueueEnqueueBuffer(ca_audio_queue, buf, 0, std::ptr::null_mut());
                    true
                })
                && AudioQueueStart(ca_audio_queue, std::ptr::null_mut()) == 0;
            if !started {
                if !ca_audio_queue.is_null() {
                    AudioQueueDispose(ca_audio_queue, true);
                }
                eprintln!("audio: no usable output; running silently");
                let mut mixer = Box::from_raw(mixer);
                std::thread::spawn(move || {
                    const SILENT_FRAMES: usize = 1024; // ~23 ms at 44.1 kHz
                    let mut scratch = vec![0f32; SILENT_FRAMES * consts::CHANNELS as usize];
                    loop {
                        std::thread::sleep(std::time::Duration::from_millis(23));
                        mixer.fill_audio_buffer(&mut scratch, SILENT_FRAMES);
                    }
                });
            }
        }

        AudioContext { mixer_ctrl }
    }
}

pub struct Sound {
    sound_id: u32,
}

impl Sound {
    /// Queue already decoded 44100 Hz stereo PCM; no codec runs on this thread.
    pub fn from_samples(ctx: &AudioContext, samples: std::sync::Arc<[f32]>) -> Sound {
        Sound { sound_id: ctx.mixer_ctrl.load_samples(samples) }
    }

    pub fn load(ctx: &AudioContext, data: &[u8]) -> Sound {
        let sound_id = ctx.mixer_ctrl.load(data);

        Sound { sound_id }
    }

    pub fn play(&self, ctx: &AudioContext, params: PlaySoundParams) -> Playback {
        ctx.mixer_ctrl.play(self.sound_id, params)
    }

    pub fn stop(&self, ctx: &AudioContext) {
        ctx.mixer_ctrl.stop_all(self.sound_id);
    }

    pub fn set_volume(&self, ctx: &AudioContext, volume: f32) {
        ctx.mixer_ctrl.set_volume_all(self.sound_id, volume);
    }

    pub fn delete(&self, ctx: &AudioContext) {
        ctx.mixer_ctrl.delete(self.sound_id);
    }
}
