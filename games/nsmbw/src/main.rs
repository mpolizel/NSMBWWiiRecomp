//! New Super Mario Bros. Wii (SMNE01) on the engine. Its addresses were found by comparing its
//! code with Super Mario Galaxy 2's (tools/find-like.py).

use sb4_host::{Code, Port};
use sb4_hw::GuestOs;

// The two addresses of game.cfg: the hooks os_save_context and os_init_context.
sb4_host::os_hooks!(save_context: orig_fn_801acdb0, init_context: orig_fn_801acfb0);

// The Wii Remotes. Its KPAD is a version between Galaxy 1's and Galaxy 2's: channels of 1400
// bytes, records of 0xB0 (its one caller reads 16 into 0xB00 bytes).
sb4_host::pad_hooks!(probe: orig_fn_801e0f40, get_info_async: orig_fn_801e12c0, control_motor: orig_fn_801e14e0);
sb4_host::speaker_hooks!(
    control: orig_fn_801e1e20,
    is_enabled: orig_fn_801e1dd0,
    can_send: orig_fn_801e35f0,
    send: orig_fn_801e3680,
    encode: orig_fn_80227ef0,
);

static PADS: sb4_host::pad::PadLibrary = sb4_host::pad::PadLibrary {
    kpad_channel0: 0x803a_1ac8,
    kpad_channel_size: 1400,
    connect_callback: sb4_host::pad::Callback::Kpad(0x550),
    repeat: 0x500,
    status_size: 0xB0,
    wpad_blocks: 0x8039_e330,
    extension_callback: 0x8E4,
    motor_enabled: Some(0x8042_aab8),
    remote_idle: Some(0x8042_a854),
    nunchuk: true,
    speaker: Some(sb4_host::pad::Speaker { volume: 0x8042_aab7 }),
    wheel: false,
};

/// The game's sounds: besides the streams, those the archive (Sound/wii_mj2d_sound.brsar) has for its
/// `PLAYER_BGM_` players: the hurry-up call, the star's tune and the drums of Yoshi.
static SOUNDS: sb4_host::sound::Nw4r = sb4_host::sound::Nw4r {
    stream: 0x8034_f218,
    number: 0x9c,
    volume: 0xb0,
    music: &[(0xaf, 0xaf), (0x66f, 0x66f), (0x78e, 0x7af)],
};

unsafe extern "Rust" {
    safe fn orig_fn_80266dc0(c: &mut sb4_host::Cpu);
}

/// `BasicSound::UpdateParam`, with the music or the effects volume in it.
#[unsafe(no_mangle)]
pub fn hle_sound_update(c: &mut sb4_host::Cpu) {
    SOUNDS.update(c, |c| orig_fn_80266dc0(c));
}

struct Game;

impl Port for Game {
    fn title(&self) -> &str {
        "New Super Mario Bros. Wii"
    }

    fn code(&self) -> Code {
        Code {
            game_id: sb4_code::GAME_ID,
            entry_point: sb4_code::ENTRY_POINT,
            functions: &sb4_code::FUNCTIONS,
            code: &sb4_code::CODE,
            noreturn: &sb4_code::NORETURN,
            idle: &sb4_code::IDLE,
            modules: &sb4_code::MODULE_TEXT,
            pokes: &sb4_code::MODULE_POKES,
            intro: &sb4_code::INTRO,
        }
    }

    fn guest_os(&self) -> GuestOs {
        // __OSDispatchInterrupt and the decrementer's callback.
        GuestOs { dispatch_interrupt: 0x801b_1610, decrementer_callback: 0x801a_b760 }
    }

    fn offers(&self) -> sb4_host::Offers {
        sb4_host::Offers { language: true, sound_classes: true, ..sb4_host::Offers::NONE }
    }

    fn commit(&self) -> Option<&'static str> {
        None
    }

    fn loads_modules(&self) -> bool {
        true
    }

    fn pads(&self) -> Option<&'static sb4_host::pad::PadLibrary> {
        Some(&PADS)
    }
}

fn main() -> std::process::ExitCode {
    sb4_host::run(&Game)
}
