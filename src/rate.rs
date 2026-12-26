//! **The rate of any clock the system, System-Top-Group, always-on, image signal processor (ISP)
//! and video output (VOUT) domains carry**, computed from the clock words a caller reads and the
//! rates the board supplies.
//!
//! A clock's word holds an enable bit, a parent choice in the six-bit multiplexer field (bits
//! 29:24) and a divider in the 24-bit divider field (bits 23:0) (\[trm-sys-crg\], \[trm-stg-crg\],
//! \[trm-aon-crg\]). [`clock_hertz`] follows those fields from the clock asked for to the
//! phase-locked loop (PLL), the oscillator or a board clock that ends its chain, and divides by
//! each divider on the way back. It reads both fields whole, as Linux, FreeBSD and OpenBSD do.
//!
//! The crate's five tables give every clock of their domain, at its number in that domain's
//! bindings: its parents in multiplexer order, whether it has a multiplexer and a divider, and each
//! field's width as the drivers give it. They transcribe Linux's `clk-starfive-jh7110-sys.c`,
//! `-stg.c`, `-aon.c`, `-isp.c` and `-vout.c` at v6.12, commit
//! `adc218676eef25575469234709c2d87185ca223a` (\[linux-sys\], \[linux-stg\], \[linux-aon\],
//! \[linux-isp\], \[linux-vout\]); FreeBSD's `jh7110_clk_sys.c`, `-stg.c` and `-aon.c` at
//! `f5f924ebd309` name the same parents and widths for the SYS, STG and always-on domains
//! (\[freebsd-sys\], \[freebsd-stg\], \[freebsd-aon\]), and FreeBSD has no ISP or VOUT clock
//! driver at that commit. The vendor U-Boot at `1ae835c25e3d` registers the same parents for the
//! clocks it keeps (\[vendor-clk-driver\]), and reads the divider of `uart3_core`, `uart4_core`
//! and `uart5_core` differently, which [`RateError::DividerFormatUnsettled`] describes.
//!
//! [trm-sys-crg]: https://doc-en.rvspace.org/JH7110/TRM/JH7110_TRM/sys_crg.html
//! [trm-stg-crg]: https://doc-en.rvspace.org/JH7110/TRM/JH7110_TRM/stg_crg.html
//! [trm-aon-crg]: https://doc-en.rvspace.org/JH7110/TRM/JH7110_TRM/aon_crg.html
//! [linux-sys]: https://github.com/torvalds/linux/blob/adc218676eef25575469234709c2d87185ca223a/drivers/clk/starfive/clk-starfive-jh7110-sys.c
//! [linux-stg]: https://github.com/torvalds/linux/blob/adc218676eef25575469234709c2d87185ca223a/drivers/clk/starfive/clk-starfive-jh7110-stg.c
//! [linux-aon]: https://github.com/torvalds/linux/blob/adc218676eef25575469234709c2d87185ca223a/drivers/clk/starfive/clk-starfive-jh7110-aon.c
//! [linux-isp]: https://github.com/torvalds/linux/blob/adc218676eef25575469234709c2d87185ca223a/drivers/clk/starfive/clk-starfive-jh7110-isp.c
//! [linux-vout]: https://github.com/torvalds/linux/blob/adc218676eef25575469234709c2d87185ca223a/drivers/clk/starfive/clk-starfive-jh7110-vout.c
//! [freebsd-sys]: https://github.com/freebsd/freebsd-src/blob/f5f924ebd30937ca3935e2ed65c434a75f05b5ef/sys/dev/clk/starfive/jh7110_clk_sys.c
//! [freebsd-stg]: https://github.com/freebsd/freebsd-src/blob/f5f924ebd30937ca3935e2ed65c434a75f05b5ef/sys/dev/clk/starfive/jh7110_clk_stg.c
//! [freebsd-aon]: https://github.com/freebsd/freebsd-src/blob/f5f924ebd30937ca3935e2ed65c434a75f05b5ef/sys/dev/clk/starfive/jh7110_clk_aon.c
//! [vendor-clk-driver]: https://github.com/starfive-tech/u-boot/blob/1ae835c25e3d8b7bc3c8981fb720f030c1892d57/drivers/clk/starfive/clk-jh7110.c

use super::*;

/// The SYS syscon's PLL2 words: `0x2c` (`DACPD`, `DSMPD`, `FBDIV`), `0x30` (`POSTDIV1` and the
/// fraction) and `0x34` (`PREDIV`), as the vendor `pll.c` masks them.
const PHASE_LOCKED_LOOP_2_WORDS: [u32; 3] = [0x2c, 0x30, 0x34];
const _: () = {
    assert!(PHASE_LOCKED_LOOP_2_WORDS[2] + 4 <= WINDOW_USED_BYTES);
};

/// The bit of the `bus_root` word that selects PLL2 over the oscillator.
const BUS_ROOT_SELECTS_PHASE_LOCKED_LOOP_2: u32 = 1 << 24;
/// `DACPD` (`PLLDACPD_MASK`, OpenBSD `stfclock.c`) in the syscon's word at `0x2c`: set in integer
/// mode and clear in fractional mode. OpenBSD, FreeBSD and Linux do not expand the name.
#[doc(alias = "PLLDACPD_MASK")]
const PHASE_LOCKED_LOOP_2_DACPD: u32 = 1 << 15;
/// `DSMPD` (`PLLDSMPD_MASK`, OpenBSD `stfclock.c`) in the syscon's word at `0x2c`: set in integer
/// mode and clear in fractional mode. OpenBSD, FreeBSD and Linux do not expand the name.
#[doc(alias = "PLLDSMPD_MASK")]
const PHASE_LOCKED_LOOP_2_DSMPD: u32 = 1 << 16;
/// `FBDIV` (`PLLFBDIV_MASK`, OpenBSD `stfclock.c`): the feedback divider in the syscon's word at
/// `0x2c`.
#[doc(alias = "PLLFBDIV_MASK")]
const PHASE_LOCKED_LOOP_2_FEEDBACK_DIVIDER_MASK: u32 = 0xfff << 17;

/// **A clock in one of the five domains' rate trees**, or a source a chain ends at.
///
/// The numeric variants carry a clock's number in its domain's bindings, the same number
/// [`ClockId::new`] takes. [`RateClock::system`], [`RateClock::system_top_group`],
/// [`RateClock::always_on`], [`RateClock::image_signal_processor`] and [`RateClock::video_output`]
/// make one from a typed clock.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum RateClock {
    /// A clock of the SYS domain.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    System(u32),
    /// A clock of the STG (System-Top-Group) domain.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    SystemTopGroup(u32),
    /// A clock of the always-on (`AON`) domain.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    AlwaysOn(u32),
    /// A clock of the ISP (image signal processor) domain.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    ImageSignalProcessor(u32),
    /// A clock of the VOUT (video output) domain.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    VideoOutput(u32),
    /// The oscillator the board wires to the chip, 24 megahertz (MHz) on a VisionFive 2.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    Oscillator,
    /// A phase-locked loop's output, by the loop's number: 0, 1 or 2.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    PhaseLockedLoop(u8),
    /// A clock the board supplies, not one of the chip's registers.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    Board(BoardClock),
}

impl RateClock {
    /// **The rate-tree clock for `clock`**, a clock of the SYS domain.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    #[must_use]
    pub const fn system(clock: ClockId<System>) -> Self {
        RateClock::System(clock.index())
    }

    /// **The rate-tree clock for `clock`**, a clock of the STG domain.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    #[must_use]
    pub const fn system_top_group(clock: ClockId<SystemTopGroup>) -> Self {
        RateClock::SystemTopGroup(clock.index())
    }

    /// **The rate-tree clock for `clock`**, a clock of the always-on domain.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    #[must_use]
    pub const fn always_on(clock: ClockId<AlwaysOn>) -> Self {
        RateClock::AlwaysOn(clock.index())
    }

    /// **The rate-tree clock for `clock`**, a clock of the ISP domain.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    #[must_use]
    pub const fn image_signal_processor(clock: ClockId<ImageSignalProcessor>) -> Self {
        RateClock::ImageSignalProcessor(clock.index())
    }

    /// **The rate-tree clock for `clock`**, a clock of the VOUT domain.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    #[must_use]
    pub const fn video_output(clock: ClockId<VideoOutput>) -> Self {
        RateClock::VideoOutput(clock.index())
    }
}

/// **A clock the board supplies** to a chain that leaves the chip's registers.
///
/// The variant names follow the external clock names in Linux's domain drivers, with the words
/// spelled out. The tables name them where a SYS, STG, `AON`, ISP or VOUT clock takes one as a
/// parent.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
#[repr(usize)]
pub enum BoardClock {
    /// `gmac0_rmii_refin`: the Ethernet port 0 reduced media-independent interface (RMII)
    /// reference input.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    Gmac0ReducedMediaIndependentInterfaceReferenceInput = 0,
    /// `gmac0_rgmii_rxin`: Ethernet port 0's reduced gigabit media-independent interface (RGMII)
    /// receive input.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    Gmac0ReducedGigabitMediaIndependentInterfaceReceiveInput = 1,
    /// `gmac1_rmii_refin`: Ethernet port 1's RMII reference input.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    Gmac1ReducedMediaIndependentInterfaceReferenceInput = 2,
    /// `gmac1_rgmii_rxin`: Ethernet port 1's RGMII receive input.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    Gmac1ReducedGigabitMediaIndependentInterfaceReceiveInput = 3,
    /// `i2stx_bclk_ext`: the Inter-Integrated Circuit Sound (I2S) transmit bit clock from the board.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    InterIntegratedCircuitSoundTransmitBitClockExternal = 4,
    /// `i2stx_lrck_ext`: the I2S transmit left-right clock from the board.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    InterIntegratedCircuitSoundTransmitLeftRightClockExternal = 5,
    /// `i2srx_bclk_ext`: the I2S receive bit clock from the board.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    InterIntegratedCircuitSoundReceiveBitClockExternal = 6,
    /// `i2srx_lrck_ext`: the I2S receive left-right clock from the board.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    InterIntegratedCircuitSoundReceiveLeftRightClockExternal = 7,
    /// `tdm_ext`: the time-division multiplexing (TDM) clock from the board.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    TimeDivisionMultiplexingExternal = 8,
    /// `mclk_ext`: the audio master clock from the board.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    MasterClockExternal = 9,
    /// `rtc_osc`: the real-time clock (RTC) oscillator, usually 32,768 hertz.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    RealTimeClockOscillator = 10,
    /// `dvp_clk`: the digital video port (DVP) clock from the board, an input to the ISP domain.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    DigitalVideoPortClockExternal = 11,
    /// `hdmitx0_pixelclk`: the HDMI transmit pixel clock, an input to the VOUT domain.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    HighDefinitionMultimediaInterfaceTransmit0PixelClockExternal = 12,
}

impl BoardClock {
    /// The number of board clocks the tables can name, for sizing [`ClockSourceRates::board_clock_hertz`].
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    pub const COUNT: usize = 13;
}

/// **How a clock's divider field divides**, in the crate's tables.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Divider {
    /// The clock has no divider and passes its parent's rate through.
    None,
    /// The clock divides by its whole 24-bit divider field. `width` is the field's width as the
    /// drivers give it, table data for the tests that check the table against them.
    Field {
        #[cfg_attr(not(test), allow(dead_code))] // Read by the table tests only.
        width: u8,
    },
    /// The sources disagree on the field's format, so the clock's rate is refused
    /// ([`RateError::DividerFormatUnsettled`]).
    Unsettled,
}

/// **One clock's place in its domain's rate tree**.
///
/// A domain's table holds one definition per clock number, so the entry's position is the clock's
/// number and the struct does not repeat it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ClockDefinition {
    /// The name Linux's driver gives the clock (`cpu_root`), for a reader checking the table
    /// against that driver.
    #[cfg_attr(not(test), allow(dead_code))] // Read by the table tests only.
    pub(crate) name: &'static str,
    /// The clock's inputs in multiplexer order. A clock with no multiplexer has one.
    pub(crate) parents: &'static [RateClock],
    /// The width in bits the drivers give the parent-choice field. Zero when the clock has no
    /// multiplexer; any other value means the six-bit field is read whole.
    pub(crate) multiplexer_width: u8,
    /// How the clock's divider field divides.
    pub(crate) divider: Divider,
}

/// **The clock words a caller read**, one slice per domain, indexed by the clock's number.
///
/// Start from [`ClockWords::new`], which holds none, and add each domain the caller read with
/// [`ClockWords::with_system`], [`ClockWords::with_system_top_group`],
/// [`ClockWords::with_always_on`], [`ClockWords::with_image_signal_processor`] and
/// [`ClockWords::with_video_output`]. A caller that reads only the words on one chain can pass that
/// much of each domain, and a caller that maps a whole window can pass it whole. A clock with a
/// multiplexer or a divider whose word is past its slice is refused
/// ([`RateError::WordNotSupplied`]) rather than read as some value.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[derive(Debug, Clone, Copy, Default)]
pub struct ClockWords<'a> {
    system: &'a [u32],
    system_top_group: &'a [u32],
    always_on: &'a [u32],
    image_signal_processor: &'a [u32],
    video_output: &'a [u32],
}

impl<'a> ClockWords<'a> {
    /// **No words of any domain**.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    #[must_use]
    pub const fn new() -> Self {
        ClockWords {
            system: &[],
            system_top_group: &[],
            always_on: &[],
            image_signal_processor: &[],
            video_output: &[],
        }
    }

    /// **These words with the SYS domain's set to `words`**, indexed by clock number.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    #[must_use]
    pub const fn with_system(self, words: &'a [u32]) -> Self {
        ClockWords {
            system: words,
            ..self
        }
    }

    /// **These words with the STG domain's set to `words`**, indexed by clock number.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    #[must_use]
    pub const fn with_system_top_group(self, words: &'a [u32]) -> Self {
        ClockWords {
            system_top_group: words,
            ..self
        }
    }

    /// **These words with the always-on domain's set to `words`**, indexed by clock number.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    #[must_use]
    pub const fn with_always_on(self, words: &'a [u32]) -> Self {
        ClockWords {
            always_on: words,
            ..self
        }
    }

    /// **These words with the ISP domain's set to `words`**, indexed by clock number.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    #[must_use]
    pub const fn with_image_signal_processor(self, words: &'a [u32]) -> Self {
        ClockWords {
            image_signal_processor: words,
            ..self
        }
    }

    /// **These words with the VOUT domain's set to `words`**, indexed by clock number.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    #[must_use]
    pub const fn with_video_output(self, words: &'a [u32]) -> Self {
        ClockWords {
            video_output: words,
            ..self
        }
    }

    /// **The word at `clock`'s number**, or `None` for a clock past its domain's slice or for a
    /// source.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    #[must_use]
    pub const fn get(&self, clock: RateClock) -> Option<u32> {
        let (index, words) = match clock {
            RateClock::System(index) => (index, self.system),
            RateClock::SystemTopGroup(index) => (index, self.system_top_group),
            RateClock::AlwaysOn(index) => (index, self.always_on),
            RateClock::ImageSignalProcessor(index) => (index, self.image_signal_processor),
            RateClock::VideoOutput(index) => (index, self.video_output),
            _ => return None,
        };
        if (index as usize) < words.len() {
            Some(words[index as usize])
        } else {
            None
        }
    }
}

/// **The rates a chain ends at**, which the board supplies: the oscillator, the three PLLs and the
/// board clocks.
///
/// A rate left at zero is one the caller does not know, and a chain that ends at it is refused
/// ([`RateError::RateNotSupplied`]). Build one with [`ClockSourceRates::new`] and assign the fields
/// the board knows.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct ClockSourceRates {
    /// The oscillator the board wires to the chip, 24 megahertz (MHz) on a VisionFive 2.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    pub oscillator_hertz: u64,
    /// Phase-locked loop 0's output.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    pub phase_locked_loop_0_hertz: u64,
    /// Phase-locked loop 1's output.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    pub phase_locked_loop_1_hertz: u64,
    /// Phase-locked loop 2's output.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    pub phase_locked_loop_2_hertz: u64,
    /// Every board clock, indexed by a [`BoardClock`]'s number. A board clock the caller does not
    /// know is zero.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    pub board_clock_hertz: [u64; BoardClock::COUNT],
}

impl ClockSourceRates {
    /// **The supplied sources with only the oscillator set**; every PLL and board clock is zero.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    #[must_use]
    pub const fn new(oscillator_hertz: u64) -> Self {
        ClockSourceRates {
            oscillator_hertz,
            phase_locked_loop_0_hertz: 0,
            phase_locked_loop_1_hertz: 0,
            phase_locked_loop_2_hertz: 0,
            board_clock_hertz: [0; BoardClock::COUNT],
        }
    }
}

/// **Why [`clock_hertz`] refused** to give a rate. It never answers a rate it cannot stand behind,
/// zero included.
///
/// # Examples
///
/// ```
/// use jh7110_clock_and_reset::{ClockSourceRates, ClockWords, RateClock, RateError, clock_hertz};
///
/// // `axi_cfg0` (SYS clock 7) with a divider field that reads zero.
/// let system = [0u32; 8];
/// let words = ClockWords::new().with_system(&system);
/// let refused = clock_hertz(RateClock::System(7), &words, &ClockSourceRates::new(24_000_000));
/// assert!(matches!(
///     refused,
///     Err(RateError::ZeroDivider { clock: RateClock::System(7), .. })
/// ));
/// ```
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum RateError {
    /// The clock is not in any table: a number past its domain's clocks, or a phase-locked loop
    /// other than 0, 1 or 2.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    #[non_exhaustive]
    UnknownClock {
        /// The clock asked for, or the parent the chain reached.
        ///
        /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
        clock: RateClock,
    },
    /// A clock on the chain has a multiplexer or a divider, and its word is past the slice the
    /// caller gave for its domain.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    #[non_exhaustive]
    WordNotSupplied {
        /// The clock whose word is missing.
        ///
        /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
        clock: RateClock,
    },
    /// A clock's multiplexer field names an input the clock does not have.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    #[non_exhaustive]
    ParentNotAnInput {
        /// The clock whose field it is.
        ///
        /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
        clock: RateClock,
        /// The input the six-bit field selects, as a number.
        ///
        /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
        parent: u32,
    },
    /// A clock's divider field reads zero. The manual gives no meaning to a zero divider, and
    /// until a board measures one the crate does not guess it.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    #[non_exhaustive]
    ZeroDivider {
        /// The clock whose field it is.
        ///
        /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
        clock: RateClock,
    },
    /// The sources disagree on the clock's divider format, so no rate is given until a board
    /// settles it. This is `uart3_core`, `uart4_core` and `uart5_core`: the manual gives a 24-bit
    /// field with a reset value of 2,560 and a maximum of 131,071; the vendor U-Boot reads 8 bits
    /// at bit 8, so 2,560 divides by 10; Linux reads the whole 24-bit field with a maximum of 10,
    /// so 2,560 divides by 2,560; and FreeBSD registers the three as gates with no divider.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    #[non_exhaustive]
    DividerFormatUnsettled {
        /// The clock whose divider it is.
        ///
        /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
        clock: RateClock,
    },
    /// The chain ends at a source whose rate the caller left at zero, so the rate is unknown.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    #[non_exhaustive]
    RateNotSupplied {
        /// The oscillator, phase-locked loop or board clock the chain ends at.
        ///
        /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
        source: RateClock,
    },
    /// The chain is longer than the crate's bound on its own tables, which no chain in them
    /// reaches.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    ChainTooLong,
}

impl core::fmt::Display for RateError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            RateError::UnknownClock { clock } => write!(f, "{clock:?} is not in any rate table"),
            RateError::WordNotSupplied { clock } => {
                write!(f, "the word of {clock:?} is past the words supplied")
            }
            RateError::ParentNotAnInput { clock, parent } => write!(
                f,
                "the multiplexer of {clock:?} selects input {parent}, which it does not have"
            ),
            RateError::ZeroDivider { clock } => {
                write!(f, "the divider field of {clock:?} reads zero")
            }
            RateError::DividerFormatUnsettled { clock } => write!(
                f,
                "the divider format of {clock:?} is unsettled, so its rate is not given"
            ),
            RateError::RateNotSupplied { source } => {
                write!(f, "the rate of {source:?} was not supplied")
            }
            RateError::ChainTooLong => f.write_str("the parent chain is longer than the bound"),
        }
    }
}

impl core::error::Error for RateError {}

/// **The longest parent chain the crate follows**, a bound on its own tables, which have no cycle;
/// their longest chain is seven clocks.
pub(crate) const MAXIMUM_RATE_CHAIN_ENTRIES: usize = 16;

/// **`clock`'s rate in hertz**, from the words read and the rates the board supplies.
///
/// The function selects the parent the clock's multiplexer field names, reads the clock's divider
/// field, and repeats until it reaches the oscillator, a PLL or a board clock. It then divides that
/// source rate by every divider on the chain. Each field is read whole: the multiplexer's six bits
/// and the divider's 24. A clock's enable bit does not affect its rate. A rate below one hertz
/// truncates to zero, as the integer division does.
///
/// # Errors
///
/// Each refusal is a [`RateError`], whose variants say what each one means. A zero divider field
/// is one of them. OpenBSD's `stfclock_get_frequency_jh7110_sys` (\[openbsd-stfclock\]), FreeBSD's
/// `jh7110_clk_recalc_freq` (\[freebsd-jh7110-clk\]) and Linux's `jh71x0_clk_recalc_rate`
/// (\[linux-jh71x0\]) each answer 0 for one. This crate refuses instead, because a zero is not a
/// rate the clock runs at and nobody has measured the hardware's reading of the field.
/// [`one_based_divider`] and the two rate functions of 0.1.0 keep their reading of a zero as one.
///
/// [openbsd-stfclock]: https://github.com/openbsd/src/blob/67bfa48e18f3f4f81c6fac4fde6b56b5a5ffc2c1/sys/arch/riscv64/dev/stfclock.c
/// [freebsd-jh7110-clk]: https://github.com/freebsd/freebsd-src/blob/f5f924ebd30937ca3935e2ed65c434a75f05b5ef/sys/dev/clk/starfive/jh7110_clk.c
/// [linux-jh71x0]: https://github.com/torvalds/linux/blob/adc218676eef25575469234709c2d87185ca223a/drivers/clk/starfive/clk-starfive-jh71x0.c
///
/// # Examples
///
/// ```
/// use jh7110_clock_and_reset::{clock_hertz, ClockSourceRates, ClockWords, RateClock};
///
/// // `bus_root` (SYS 5) selects the oscillator and `axi_cfg0` (SYS 7) divides by 3.
/// let mut system = [0u32; 8];
/// system[7] = 3;
/// let words = ClockWords::new().with_system(&system);
/// let rates = ClockSourceRates::new(24_000_000);
/// assert_eq!(clock_hertz(RateClock::System(7), &words, &rates), Ok(8_000_000));
/// ```
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
pub const fn clock_hertz(
    clock: RateClock,
    words: &ClockWords<'_>,
    rates: &ClockSourceRates,
) -> Result<u64, RateError> {
    clock_hertz_within(clock, words, rates, MAXIMUM_RATE_CHAIN_ENTRIES)
}

/// **[`clock_hertz`] with the chain bound a parameter**, so the tests can reach the bound the
/// crate's own tables never do.
pub(crate) const fn clock_hertz_within(
    clock: RateClock,
    words: &ClockWords<'_>,
    rates: &ClockSourceRates,
    maximum_chain_entries: usize,
) -> Result<u64, RateError> {
    if let Some(hertz) = root_hertz(clock, rates) {
        return supplied(clock, hertz);
    }
    // The product of the dividers, saturating: a product past `u64::MAX` divides any `u64` rate
    // to zero, so saturation cannot change the answer.
    let mut divisor: u128 = 1;
    let mut depth = 0;
    let mut clock = clock;
    loop {
        if depth == maximum_chain_entries {
            return Err(RateError::ChainTooLong);
        }
        let Some(definition) = clock_definition(clock) else {
            return Err(RateError::UnknownClock { clock });
        };
        let word =
            if definition.multiplexer_width == 0 && matches!(definition.divider, Divider::None) {
                0
            } else if let Some(word) = words.get(clock) {
                word
            } else {
                return Err(RateError::WordNotSupplied { clock });
            };
        let parent = match selected_parent(definition, word) {
            Ok(parent) => parent,
            Err(parent) => return Err(RateError::ParentNotAnInput { clock, parent }),
        };
        match definition.divider {
            Divider::None => {}
            Divider::Field { .. } => {
                let divider = word & CLOCK_DIVIDER_MASK;
                if divider == 0 {
                    return Err(RateError::ZeroDivider { clock });
                }
                divisor = divisor.saturating_mul(divider as u128);
            }
            Divider::Unsettled => return Err(RateError::DividerFormatUnsettled { clock }),
        }
        depth += 1;
        if let Some(hertz) = root_hertz(parent, rates) {
            return match supplied(parent, hertz) {
                Ok(hertz) => Ok((hertz as u128 / divisor) as u64),
                Err(error) => Err(error),
            };
        }
        clock = parent;
    }
}

/// **`hertz` as the rate of `source`**, refused when the caller left it at zero.
const fn supplied(source: RateClock, hertz: u64) -> Result<u64, RateError> {
    if hertz == 0 {
        Err(RateError::RateNotSupplied { source })
    } else {
        Ok(hertz)
    }
}

/// **The definition at `clock`'s number**, or `None` for a source or a number past the table.
const fn clock_definition(clock: RateClock) -> Option<&'static ClockDefinition> {
    let (index, tree): (u32, &'static [ClockDefinition]) = match clock {
        RateClock::System(index) => (index, &SYSTEM_CLOCK_TREE),
        RateClock::SystemTopGroup(index) => (index, &SYSTEM_TOP_GROUP_CLOCK_TREE),
        RateClock::AlwaysOn(index) => (index, &ALWAYS_ON_CLOCK_TREE),
        RateClock::ImageSignalProcessor(index) => (index, &IMAGE_SIGNAL_PROCESSOR_CLOCK_TREE),
        RateClock::VideoOutput(index) => (index, &VIDEO_OUTPUT_CLOCK_TREE),
        _ => return None,
    };
    if (index as usize) < tree.len() {
        Some(&tree[index as usize])
    } else {
        None
    }
}

/// **The parent `definition`'s word selects**, or the six-bit field's value when it names no
/// input. A clock with no multiplexer has one parent and does not read the field.
const fn selected_parent(definition: &ClockDefinition, word: u32) -> Result<RateClock, u32> {
    let parent = if definition.multiplexer_width == 0 {
        0
    } else {
        (word & CLOCK_MULTIPLEXER_MASK) >> CLOCK_MUX_SHIFT
    };
    if (parent as usize) < definition.parents.len() {
        Ok(definition.parents[parent as usize])
    } else {
        Err(parent)
    }
}

/// **The rate `clock` supplies**, or `None` when it is a register clock rather than a source.
const fn root_hertz(clock: RateClock, rates: &ClockSourceRates) -> Option<u64> {
    match clock {
        RateClock::Oscillator => Some(rates.oscillator_hertz),
        RateClock::PhaseLockedLoop(0) => Some(rates.phase_locked_loop_0_hertz),
        RateClock::PhaseLockedLoop(1) => Some(rates.phase_locked_loop_1_hertz),
        RateClock::PhaseLockedLoop(2) => Some(rates.phase_locked_loop_2_hertz),
        RateClock::Board(board) => Some(rates.board_clock_hertz[board as usize]),
        _ => None,
    }
}

/// **The divider kind a table row's width gives**: none for zero, the whole field otherwise.
const fn divider_of_width(width: u8) -> Divider {
    if width == 0 {
        Divider::None
    } else {
        Divider::Field { width }
    }
}

/// One table entry: its Linux name, its parents in multiplexer order, the multiplexer's width and
/// the divider's width, or `unsettled` for a divider whose format the sources disagree on.
macro_rules! clock {
    ($name:literal, [$($parent:expr),*], $multiplexer_width:literal, unsettled) => {
        ClockDefinition {
            name: $name,
            parents: &[$($parent),*],
            multiplexer_width: $multiplexer_width,
            divider: Divider::Unsettled,
        }
    };
    ($name:literal, [$($parent:expr),*], $multiplexer_width:literal, $divider_width:literal) => {
        ClockDefinition {
            name: $name,
            parents: &[$($parent),*],
            multiplexer_width: $multiplexer_width,
            divider: divider_of_width($divider_width),
        }
    };
}

/// **What [`Device::set_rate`] did**: the clock's word before and after, and the rates.
///
/// # Examples
///
/// ```
/// use jh7110_clock_and_reset::{Device, Registers, WindowName};
///
/// struct Zero;
/// impl Registers for Zero {
///     fn is_held(&self, _window: WindowName) -> bool { true }
///     fn read(&mut self, _window: WindowName, _offset: u32) -> u32 { 0 }
///     fn write(&mut self, _window: WindowName, _offset: u32, _value: u32) {}
/// }
/// let rate = Device::at(0x1602_0000)
///     .expect("the microSD controller is in the table")
///     .set_rate(&mut Zero, 24_000_000)
///     .expect("the oscillator is at or below the ask");
/// assert_eq!(rate.parent_hertz(), 24_000_000);
/// ```
///
/// Name: ratified 2026-12-26 (calef, `jh7110_clock_and_reset#71`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Rate {
    before: u32,
    after: u32,
    parent_hertz: u64,
    hertz: u64,
}

impl Rate {
    /// The clock's word before the store.
    ///
    /// # Examples
    ///
    /// ```
    /// use jh7110_clock_and_reset::{Device, Registers, WindowName};
    ///
    /// struct Zero;
    /// impl Registers for Zero {
    ///     fn is_held(&self, _window: WindowName) -> bool { true }
    ///     fn read(&mut self, _window: WindowName, _offset: u32) -> u32 { 0 }
    ///     fn write(&mut self, _window: WindowName, _offset: u32, _value: u32) {}
    /// }
    /// let rate = Device::at(0x1602_0000).unwrap()
    ///     .set_rate(&mut Zero, 24_000_000).unwrap();
    /// assert_eq!(rate.clock_word_before(), 0);
    /// ```
    ///
    /// Name: ratified 2026-12-26 (calef, `jh7110_clock_and_reset#71`).
    #[must_use]
    pub const fn clock_word_before(&self) -> u32 {
        self.before
    }

    /// The word read back after it.
    ///
    /// # Examples
    ///
    /// ```
    /// use jh7110_clock_and_reset::{Device, Registers, WindowName};
    ///
    /// struct Zero;
    /// impl Registers for Zero {
    ///     fn is_held(&self, _window: WindowName) -> bool { true }
    ///     fn read(&mut self, _window: WindowName, _offset: u32) -> u32 { 0 }
    ///     fn write(&mut self, _window: WindowName, _offset: u32, _value: u32) {}
    /// }
    /// let rate = Device::at(0x1602_0000).unwrap()
    ///     .set_rate(&mut Zero, 24_000_000).unwrap();
    /// assert_eq!(rate.clock_word_after(), 0);
    /// ```
    ///
    /// Name: ratified 2026-12-26 (calef, `jh7110_clock_and_reset#71`).
    #[must_use]
    pub const fn clock_word_after(&self) -> u32 {
        self.after
    }

    /// The parent's rate, from the silicon's own words.
    ///
    /// # Examples
    ///
    /// ```
    /// use jh7110_clock_and_reset::{Device, Registers, WindowName};
    ///
    /// struct Zero;
    /// impl Registers for Zero {
    ///     fn is_held(&self, _window: WindowName) -> bool { true }
    ///     fn read(&mut self, _window: WindowName, _offset: u32) -> u32 { 0 }
    ///     fn write(&mut self, _window: WindowName, _offset: u32, _value: u32) {}
    /// }
    /// let rate = Device::at(0x1602_0000).unwrap()
    ///     .set_rate(&mut Zero, 24_000_000).unwrap();
    /// assert_eq!(rate.parent_hertz(), 24_000_000);
    /// ```
    ///
    /// Name: ratified 2026-12-26 (calef, `jh7110_clock_and_reset#71`).
    #[must_use]
    pub const fn parent_hertz(&self) -> u64 {
        self.parent_hertz
    }

    /// The rate the clock now runs at.
    ///
    /// # Examples
    ///
    /// ```
    /// use jh7110_clock_and_reset::{Device, Registers, WindowName};
    ///
    /// struct Zero;
    /// impl Registers for Zero {
    ///     fn is_held(&self, _window: WindowName) -> bool { true }
    ///     fn read(&mut self, _window: WindowName, _offset: u32) -> u32 { 0 }
    ///     fn write(&mut self, _window: WindowName, _offset: u32, _value: u32) {}
    /// }
    /// let rate = Device::at(0x1602_0000).unwrap()
    ///     .set_rate(&mut Zero, 24_000_000).unwrap();
    /// assert_eq!(rate.hertz(), 24_000_000);
    /// ```
    ///
    /// Name: ratified 2026-12-26 (calef, `jh7110_clock_and_reset#71`).
    #[must_use]
    pub const fn hertz(&self) -> u64 {
        self.hertz
    }
}

/// **The SYS domain's rate tree**, one definition per clock number.
#[allow(clippy::large_const_arrays)] // `clock_hertz` is a `const fn`, which cannot read a static.
pub(crate) const SYSTEM_CLOCK_TREE: [ClockDefinition; 190] = [
    clock!(
        "cpu_root",
        [RateClock::Oscillator, RateClock::PhaseLockedLoop(0)],
        1,
        0
    ),
    clock!("cpu_core", [RateClock::System(0)], 0, 3),
    clock!("cpu_bus", [RateClock::System(1)], 0, 2),
    clock!(
        "gpu_root",
        [RateClock::PhaseLockedLoop(2), RateClock::PhaseLockedLoop(1)],
        1,
        0
    ),
    clock!(
        "perh_root",
        [RateClock::PhaseLockedLoop(0), RateClock::PhaseLockedLoop(2)],
        1,
        2
    ),
    clock!(
        "bus_root",
        [RateClock::Oscillator, RateClock::PhaseLockedLoop(2)],
        1,
        0
    ),
    clock!("nocstg_bus", [RateClock::System(5)], 0, 2),
    clock!("axi_cfg0", [RateClock::System(5)], 0, 2),
    clock!("stg_axiahb", [RateClock::System(7)], 0, 2),
    clock!("ahb0", [RateClock::System(8)], 0, 0),
    clock!("ahb1", [RateClock::System(8)], 0, 0),
    clock!("apb_bus", [RateClock::System(8)], 0, 4),
    clock!("apb0", [RateClock::System(11)], 0, 0),
    clock!("pll0_div2", [RateClock::PhaseLockedLoop(0)], 0, 2),
    clock!("pll1_div2", [RateClock::PhaseLockedLoop(1)], 0, 2),
    clock!("pll2_div2", [RateClock::PhaseLockedLoop(2)], 0, 2),
    clock!("audio_root", [RateClock::PhaseLockedLoop(2)], 0, 4),
    clock!("mclk_inner", [RateClock::System(16)], 0, 7),
    clock!(
        "mclk",
        [
            RateClock::System(17),
            RateClock::Board(BoardClock::MasterClockExternal)
        ],
        1,
        0
    ),
    clock!("mclk_out", [RateClock::System(17)], 0, 0),
    clock!(
        "isp_2x",
        [RateClock::PhaseLockedLoop(2), RateClock::PhaseLockedLoop(1)],
        1,
        4
    ),
    clock!("isp_axi", [RateClock::System(20)], 0, 3),
    clock!("gclk0", [RateClock::System(13)], 0, 6),
    clock!("gclk1", [RateClock::System(14)], 0, 6),
    clock!("gclk2", [RateClock::System(15)], 0, 6),
    clock!("core", [RateClock::System(1)], 0, 0),
    clock!("core1", [RateClock::System(1)], 0, 0),
    clock!("core2", [RateClock::System(1)], 0, 0),
    clock!("core3", [RateClock::System(1)], 0, 0),
    clock!("core4", [RateClock::System(1)], 0, 0),
    clock!("debug", [RateClock::System(2)], 0, 0),
    clock!("rtc_toggle", [RateClock::Oscillator], 0, 3),
    clock!("trace0", [RateClock::System(1)], 0, 0),
    clock!("trace1", [RateClock::System(1)], 0, 0),
    clock!("trace2", [RateClock::System(1)], 0, 0),
    clock!("trace3", [RateClock::System(1)], 0, 0),
    clock!("trace4", [RateClock::System(1)], 0, 0),
    clock!("trace_com", [RateClock::System(2)], 0, 0),
    clock!("noc_bus_cpu_axi", [RateClock::System(2)], 0, 0),
    clock!("noc_bus_axicfg0_axi", [RateClock::System(7)], 0, 0),
    clock!("osc_div2", [RateClock::Oscillator], 0, 2),
    clock!("pll1_div4", [RateClock::System(14)], 0, 2),
    clock!("pll1_div8", [RateClock::System(41)], 0, 2),
    clock!(
        "ddr_bus",
        [
            RateClock::System(40),
            RateClock::System(14),
            RateClock::System(41),
            RateClock::System(42)
        ],
        2,
        0
    ),
    clock!("ddr_axi", [RateClock::System(43)], 0, 0),
    clock!("gpu_core", [RateClock::System(3)], 0, 3),
    clock!("gpu_core_clk", [RateClock::System(45)], 0, 0),
    clock!("gpu_sys_clk", [RateClock::System(21)], 0, 0),
    clock!("gpu_apb", [RateClock::System(11)], 0, 0),
    clock!("gpu_rtc_toggle", [RateClock::Oscillator], 0, 4),
    clock!("noc_bus_gpu_axi", [RateClock::System(45)], 0, 0),
    clock!("isp_top_core", [RateClock::System(20)], 0, 0),
    clock!("isp_top_axi", [RateClock::System(21)], 0, 0),
    clock!("noc_bus_isp_axi", [RateClock::System(21)], 0, 0),
    clock!("hifi4_core", [RateClock::System(5)], 0, 4),
    clock!("hifi4_axi", [RateClock::System(54)], 0, 2),
    clock!("axi_cfg1_main", [RateClock::System(21)], 0, 0),
    clock!("axi_cfg1_ahb", [RateClock::System(9)], 0, 0),
    clock!("vout_src", [RateClock::PhaseLockedLoop(2)], 0, 0),
    clock!("vout_axi", [RateClock::PhaseLockedLoop(2)], 0, 3),
    clock!("noc_bus_disp_axi", [RateClock::System(59)], 0, 0),
    clock!("vout_top_ahb", [RateClock::System(10)], 0, 0),
    clock!("vout_top_axi", [RateClock::System(59)], 0, 0),
    clock!("vout_top_hdmitx0_mclk", [RateClock::System(18)], 0, 0),
    clock!("vout_top_mipiphy_ref", [RateClock::Oscillator], 0, 2),
    clock!("jpegc_axi", [RateClock::PhaseLockedLoop(2)], 0, 5),
    clock!("codaj12_axi", [RateClock::System(65)], 0, 0),
    clock!("codaj12_core", [RateClock::PhaseLockedLoop(2)], 0, 5),
    clock!("codaj12_apb", [RateClock::System(11)], 0, 0),
    clock!("vdec_axi", [RateClock::System(5)], 0, 3),
    clock!("wave511_axi", [RateClock::System(69)], 0, 0),
    clock!("wave511_bpu", [RateClock::System(5)], 0, 3),
    clock!("wave511_vce", [RateClock::PhaseLockedLoop(0)], 0, 3),
    clock!("wave511_apb", [RateClock::System(11)], 0, 0),
    clock!("vdec_jpg", [RateClock::System(65)], 0, 0),
    clock!("vdec_main", [RateClock::System(69)], 0, 0),
    clock!("noc_bus_vdec_axi", [RateClock::System(69)], 0, 0),
    clock!("venc_axi", [RateClock::PhaseLockedLoop(2)], 0, 4),
    clock!("wave420l_axi", [RateClock::System(77)], 0, 0),
    clock!("wave420l_bpu", [RateClock::PhaseLockedLoop(2)], 0, 4),
    clock!("wave420l_vce", [RateClock::PhaseLockedLoop(2)], 0, 4),
    clock!("wave420l_apb", [RateClock::System(11)], 0, 0),
    clock!("noc_bus_venc_axi", [RateClock::System(77)], 0, 0),
    clock!("axi_cfg0_main_div", [RateClock::System(10)], 0, 0),
    clock!("axi_cfg0_main", [RateClock::System(7)], 0, 0),
    clock!("axi_cfg0_hifi4", [RateClock::System(55)], 0, 0),
    clock!("aximem2_axi", [RateClock::System(7)], 0, 0),
    clock!("qspi_ahb", [RateClock::System(10)], 0, 0),
    clock!("qspi_apb", [RateClock::System(11)], 0, 0),
    clock!("qspi_ref_src", [RateClock::PhaseLockedLoop(0)], 0, 5),
    clock!(
        "qspi_ref",
        [RateClock::Oscillator, RateClock::System(89)],
        1,
        0
    ),
    clock!("sdio0_ahb", [RateClock::System(9)], 0, 0),
    clock!("sdio1_ahb", [RateClock::System(9)], 0, 0),
    clock!("sdio0_sdcard", [RateClock::System(7)], 0, 4),
    clock!("sdio1_sdcard", [RateClock::System(7)], 0, 4),
    clock!("usb_125m", [RateClock::PhaseLockedLoop(0)], 0, 4),
    clock!("noc_bus_stg_axi", [RateClock::System(6)], 0, 0),
    clock!("gmac1_ahb", [RateClock::System(9)], 0, 0),
    clock!("gmac1_axi", [RateClock::System(8)], 0, 0),
    clock!("gmac_src", [RateClock::PhaseLockedLoop(0)], 0, 3),
    clock!("gmac1_gtxclk", [RateClock::PhaseLockedLoop(0)], 0, 4),
    clock!(
        "gmac1_rmii_rtx",
        [RateClock::Board(
            BoardClock::Gmac1ReducedMediaIndependentInterfaceReferenceInput
        )],
        0,
        5
    ),
    clock!("gmac1_ptp", [RateClock::System(99)], 0, 5),
    clock!(
        "gmac1_rx",
        [
            RateClock::Board(BoardClock::Gmac1ReducedGigabitMediaIndependentInterfaceReceiveInput),
            RateClock::System(101)
        ],
        1,
        0
    ),
    clock!("gmac1_rx_inv", [RateClock::System(103)], 0, 0),
    clock!(
        "gmac1_tx",
        [RateClock::System(100), RateClock::System(101)],
        1,
        0
    ),
    clock!("gmac1_tx_inv", [RateClock::System(105)], 0, 0),
    clock!("gmac1_gtxc", [RateClock::System(100)], 0, 0),
    clock!("gmac0_gtxclk", [RateClock::PhaseLockedLoop(0)], 0, 4),
    clock!("gmac0_ptp", [RateClock::System(99)], 0, 5),
    clock!("gmac_phy", [RateClock::System(99)], 0, 5),
    clock!("gmac0_gtxc", [RateClock::System(108)], 0, 0),
    clock!("iomux_apb", [RateClock::System(11)], 0, 0),
    clock!("mailbox_apb", [RateClock::System(11)], 0, 0),
    clock!("int_ctrl_apb", [RateClock::System(11)], 0, 0),
    clock!("can0_apb", [RateClock::System(11)], 0, 0),
    clock!("can0_timer", [RateClock::Oscillator], 0, 5),
    clock!("can0_can", [RateClock::System(4)], 0, 6),
    clock!("can1_apb", [RateClock::System(11)], 0, 0),
    clock!("can1_timer", [RateClock::Oscillator], 0, 5),
    clock!("can1_can", [RateClock::System(4)], 0, 6),
    clock!("pwm_apb", [RateClock::System(11)], 0, 0),
    clock!("wdt_apb", [RateClock::System(11)], 0, 0),
    clock!("wdt_core", [RateClock::Oscillator], 0, 0),
    clock!("timer_apb", [RateClock::System(11)], 0, 0),
    clock!("timer0", [RateClock::Oscillator], 0, 0),
    clock!("timer1", [RateClock::Oscillator], 0, 0),
    clock!("timer2", [RateClock::Oscillator], 0, 0),
    clock!("timer3", [RateClock::Oscillator], 0, 0),
    clock!("temp_apb", [RateClock::System(11)], 0, 0),
    clock!("temp_core", [RateClock::Oscillator], 0, 5),
    clock!("spi0_apb", [RateClock::System(12)], 0, 0),
    clock!("spi1_apb", [RateClock::System(12)], 0, 0),
    clock!("spi2_apb", [RateClock::System(12)], 0, 0),
    clock!("spi3_apb", [RateClock::System(11)], 0, 0),
    clock!("spi4_apb", [RateClock::System(11)], 0, 0),
    clock!("spi5_apb", [RateClock::System(11)], 0, 0),
    clock!("spi6_apb", [RateClock::System(11)], 0, 0),
    clock!("i2c0_apb", [RateClock::System(12)], 0, 0),
    clock!("i2c1_apb", [RateClock::System(12)], 0, 0),
    clock!("i2c2_apb", [RateClock::System(12)], 0, 0),
    clock!("i2c3_apb", [RateClock::System(11)], 0, 0),
    clock!("i2c4_apb", [RateClock::System(11)], 0, 0),
    clock!("i2c5_apb", [RateClock::System(11)], 0, 0),
    clock!("i2c6_apb", [RateClock::System(11)], 0, 0),
    clock!("uart0_apb", [RateClock::System(12)], 0, 0),
    clock!("uart0_core", [RateClock::Oscillator], 0, 0),
    clock!("uart1_apb", [RateClock::System(12)], 0, 0),
    clock!("uart1_core", [RateClock::Oscillator], 0, 0),
    clock!("uart2_apb", [RateClock::System(12)], 0, 0),
    clock!("uart2_core", [RateClock::Oscillator], 0, 0),
    clock!("uart3_apb", [RateClock::System(12)], 0, 0),
    clock!("uart3_core", [RateClock::System(4)], 0, unsettled),
    clock!("uart4_apb", [RateClock::System(12)], 0, 0),
    clock!("uart4_core", [RateClock::System(4)], 0, unsettled),
    clock!("uart5_apb", [RateClock::System(12)], 0, 0),
    clock!("uart5_core", [RateClock::System(4)], 0, unsettled),
    clock!("pwmdac_apb", [RateClock::System(12)], 0, 0),
    clock!("pwmdac_core", [RateClock::System(16)], 0, 9),
    clock!("spdif_apb", [RateClock::System(12)], 0, 0),
    clock!("spdif_core", [RateClock::System(18)], 0, 0),
    clock!("i2stx0_apb", [RateClock::System(12)], 0, 0),
    clock!("i2stx0_bclk_mst", [RateClock::System(18)], 0, 6),
    clock!("i2stx0_bclk_mst_inv", [RateClock::System(162)], 0, 0),
    clock!(
        "i2stx0_lrck_mst",
        [RateClock::System(163), RateClock::System(162)],
        1,
        7
    ),
    clock!(
        "i2stx0_bclk",
        [
            RateClock::System(162),
            RateClock::Board(BoardClock::InterIntegratedCircuitSoundTransmitBitClockExternal)
        ],
        1,
        0
    ),
    clock!("i2stx0_bclk_inv", [RateClock::System(165)], 0, 0),
    clock!(
        "i2stx0_lrck",
        [
            RateClock::System(164),
            RateClock::Board(BoardClock::InterIntegratedCircuitSoundTransmitLeftRightClockExternal)
        ],
        1,
        0
    ),
    clock!("i2stx1_apb", [RateClock::System(12)], 0, 0),
    clock!("i2stx1_bclk_mst", [RateClock::System(18)], 0, 6),
    clock!("i2stx1_bclk_mst_inv", [RateClock::System(169)], 0, 0),
    clock!(
        "i2stx1_lrck_mst",
        [RateClock::System(170), RateClock::System(169)],
        1,
        7
    ),
    clock!(
        "i2stx1_bclk",
        [
            RateClock::System(169),
            RateClock::Board(BoardClock::InterIntegratedCircuitSoundTransmitBitClockExternal)
        ],
        1,
        0
    ),
    clock!("i2stx1_bclk_inv", [RateClock::System(172)], 0, 0),
    clock!(
        "i2stx1_lrck",
        [
            RateClock::System(171),
            RateClock::Board(BoardClock::InterIntegratedCircuitSoundTransmitLeftRightClockExternal)
        ],
        1,
        0
    ),
    clock!("i2srx_apb", [RateClock::System(12)], 0, 0),
    clock!("i2srx_bclk_mst", [RateClock::System(18)], 0, 6),
    clock!("i2srx_bclk_mst_inv", [RateClock::System(176)], 0, 0),
    clock!(
        "i2srx_lrck_mst",
        [RateClock::System(177), RateClock::System(176)],
        1,
        7
    ),
    clock!(
        "i2srx_bclk",
        [
            RateClock::System(176),
            RateClock::Board(BoardClock::InterIntegratedCircuitSoundReceiveBitClockExternal)
        ],
        1,
        0
    ),
    clock!("i2srx_bclk_inv", [RateClock::System(179)], 0, 0),
    clock!(
        "i2srx_lrck",
        [
            RateClock::System(178),
            RateClock::Board(BoardClock::InterIntegratedCircuitSoundReceiveLeftRightClockExternal)
        ],
        1,
        0
    ),
    clock!("pdm_dmic", [RateClock::System(18)], 0, 7),
    clock!("pdm_apb", [RateClock::System(12)], 0, 0),
    clock!("tdm_ahb", [RateClock::System(9)], 0, 0),
    clock!("tdm_apb", [RateClock::System(12)], 0, 0),
    clock!("tdm_internal", [RateClock::System(18)], 0, 7),
    clock!(
        "tdm_tdm",
        [
            RateClock::System(186),
            RateClock::Board(BoardClock::TimeDivisionMultiplexingExternal)
        ],
        1,
        0
    ),
    clock!("tdm_tdm_inv", [RateClock::System(187)], 0, 0),
    clock!("jtag_certification_trng", [RateClock::Oscillator], 0, 3),
];

/// **The STG domain's rate tree**, one definition per clock number.
#[allow(clippy::large_const_arrays)] // `clock_hertz` is a `const fn`, which cannot read a static.
pub(crate) const SYSTEM_TOP_GROUP_CLOCK_TREE: [ClockDefinition; 29] = [
    clock!("hifi4_clk_core", [RateClock::System(54)], 0, 0),
    clock!("usb0_apb", [RateClock::System(11)], 0, 0),
    clock!("usb0_utmi_apb", [RateClock::System(11)], 0, 0),
    clock!("usb0_axi", [RateClock::System(8)], 0, 0),
    clock!("usb0_lpm", [RateClock::Oscillator], 0, 2),
    clock!("usb0_stb", [RateClock::Oscillator], 0, 3),
    clock!("usb0_app_125", [RateClock::System(95)], 0, 0),
    clock!("usb0_refclk", [RateClock::Oscillator], 0, 2),
    clock!("pcie0_axi_mst0", [RateClock::System(8)], 0, 0),
    clock!("pcie0_apb", [RateClock::System(11)], 0, 0),
    clock!("pcie0_tl", [RateClock::System(8)], 0, 0),
    clock!("pcie1_axi_mst0", [RateClock::System(8)], 0, 0),
    clock!("pcie1_apb", [RateClock::System(11)], 0, 0),
    clock!("pcie1_tl", [RateClock::System(8)], 0, 0),
    clock!("pcie_slv_main", [RateClock::System(8)], 0, 0),
    clock!("sec_ahb", [RateClock::System(8)], 0, 0),
    clock!("sec_misc_ahb", [RateClock::System(8)], 0, 0),
    clock!("mtrx_grp0_main", [RateClock::System(2)], 0, 0),
    clock!("mtrx_grp0_bus", [RateClock::System(6)], 0, 0),
    clock!("mtrx_grp0_stg", [RateClock::System(8)], 0, 0),
    clock!("mtrx_grp1_main", [RateClock::System(2)], 0, 0),
    clock!("mtrx_grp1_bus", [RateClock::System(6)], 0, 0),
    clock!("mtrx_grp1_stg", [RateClock::System(8)], 0, 0),
    clock!("mtrx_grp1_hifi", [RateClock::System(55)], 0, 0),
    clock!("e2_rtc", [RateClock::Oscillator], 0, 5),
    clock!("e2_core", [RateClock::System(8)], 0, 0),
    clock!("e2_dbg", [RateClock::System(8)], 0, 0),
    clock!("dma1p_axi", [RateClock::System(8)], 0, 0),
    clock!("dma1p_ahb", [RateClock::System(8)], 0, 0),
];

/// **The always-on (`AON`) domain's rate tree**, one definition per clock number.
#[allow(clippy::large_const_arrays)] // `clock_hertz` is a `const fn`, which cannot read a static.
pub(crate) const ALWAYS_ON_CLOCK_TREE: [ClockDefinition; 14] = [
    clock!("osc_div4", [RateClock::Oscillator], 0, 3),
    clock!(
        "apb_func",
        [RateClock::AlwaysOn(0), RateClock::Oscillator],
        1,
        0
    ),
    clock!("gmac0_ahb", [RateClock::System(8)], 0, 0),
    clock!("gmac0_axi", [RateClock::System(8)], 0, 0),
    clock!(
        "gmac0_rmii_rtx",
        [RateClock::Board(
            BoardClock::Gmac0ReducedMediaIndependentInterfaceReferenceInput
        )],
        0,
        5
    ),
    clock!(
        "gmac0_tx",
        [RateClock::System(108), RateClock::AlwaysOn(4)],
        1,
        0
    ),
    clock!("gmac0_tx_inv", [RateClock::AlwaysOn(5)], 0, 0),
    clock!(
        "gmac0_rx",
        [
            RateClock::Board(BoardClock::Gmac0ReducedGigabitMediaIndependentInterfaceReceiveInput),
            RateClock::AlwaysOn(4)
        ],
        1,
        0
    ),
    clock!("gmac0_rx_inv", [RateClock::AlwaysOn(7)], 0, 0),
    clock!("otpc_apb", [RateClock::System(11)], 0, 0),
    clock!("rtc_apb", [RateClock::System(11)], 0, 0),
    clock!("rtc_internal", [RateClock::Oscillator], 0, 10),
    clock!(
        "rtc_32k",
        [
            RateClock::Board(BoardClock::RealTimeClockOscillator),
            RateClock::AlwaysOn(11)
        ],
        1,
        0
    ),
    clock!("rtc_cal", [RateClock::Oscillator], 0, 0),
];

/// **The ISP domain's rate tree**, one definition per clock number.
///
/// The ISP domain's own clocks sit on the SYS domain's `isp_top_core` (51) and `isp_top_axi`
/// (52); `dvp_clk` is a board clock no register on the chip makes.
#[allow(clippy::large_const_arrays)] // `clock_hertz` is a `const fn`, which cannot read a static.
pub(crate) const IMAGE_SIGNAL_PROCESSOR_CLOCK_TREE: [ClockDefinition; 14] = [
    clock!("dom4_apb_func", [RateClock::System(52)], 0, 4),
    clock!("mipi_rx0_pxl", [RateClock::System(51)], 0, 4),
    clock!(
        "dvp_inv",
        [RateClock::Board(BoardClock::DigitalVideoPortClockExternal)],
        0,
        0
    ),
    clock!("m31dphy_cfg_in", [RateClock::System(51)], 0, 5),
    clock!("m31dphy_ref_in", [RateClock::System(51)], 0, 5),
    clock!("m31dphy_tx_esc_lan0", [RateClock::System(51)], 0, 6),
    clock!("vin_apb", [RateClock::ImageSignalProcessor(0)], 0, 0),
    clock!("vin_sys", [RateClock::System(51)], 0, 4),
    clock!("vin_pixel_if0", [RateClock::ImageSignalProcessor(1)], 0, 0),
    clock!("vin_pixel_if1", [RateClock::ImageSignalProcessor(1)], 0, 0),
    clock!("vin_pixel_if2", [RateClock::ImageSignalProcessor(1)], 0, 0),
    clock!("vin_pixel_if3", [RateClock::ImageSignalProcessor(1)], 0, 0),
    clock!(
        "vin_p_axi_wr",
        [
            RateClock::ImageSignalProcessor(1),
            RateClock::ImageSignalProcessor(2)
        ],
        1,
        0
    ),
    clock!(
        "ispv2_top_wrapper_c",
        [
            RateClock::ImageSignalProcessor(1),
            RateClock::ImageSignalProcessor(2)
        ],
        1,
        0
    ),
];

/// **The VOUT domain's rate tree**, one definition per clock number.
///
/// The VOUT domain's own clocks sit on the SYS domain's `vout_src` (58), `vout_top_ahb` (61),
/// `vout_top_axi` (62), `vout_top_hdmitx0_mclk` (63) and `i2stx0_bclk` (165);
/// `hdmitx0_pixelclk` is a board clock no register on the chip makes.
#[allow(clippy::large_const_arrays)] // `clock_hertz` is a `const fn`, which cannot read a static.
pub(crate) const VIDEO_OUTPUT_CLOCK_TREE: [ClockDefinition; 18] = [
    clock!("apb", [RateClock::System(61)], 0, 4),
    clock!("dc8200_pix", [RateClock::System(58)], 0, 6),
    clock!("dsi_sys", [RateClock::System(58)], 0, 5),
    clock!("tx_esc", [RateClock::System(61)], 0, 5),
    clock!("dc8200_axi", [RateClock::System(62)], 0, 0),
    clock!("dc8200_core", [RateClock::System(62)], 0, 0),
    clock!("dc8200_ahb", [RateClock::System(61)], 0, 0),
    clock!(
        "dc8200_pix0",
        [
            RateClock::VideoOutput(1),
            RateClock::Board(
                BoardClock::HighDefinitionMultimediaInterfaceTransmit0PixelClockExternal
            )
        ],
        1,
        0
    ),
    clock!(
        "dc8200_pix1",
        [
            RateClock::VideoOutput(1),
            RateClock::Board(
                BoardClock::HighDefinitionMultimediaInterfaceTransmit0PixelClockExternal
            )
        ],
        1,
        0
    ),
    clock!(
        "dom_vout_top_lcd",
        [RateClock::VideoOutput(7), RateClock::VideoOutput(8)],
        1,
        0
    ),
    clock!("dsiTx_apb", [RateClock::VideoOutput(2)], 0, 0),
    clock!("dsiTx_sys", [RateClock::VideoOutput(2)], 0, 0),
    clock!(
        "dsiTx_dpi",
        [
            RateClock::VideoOutput(1),
            RateClock::Board(
                BoardClock::HighDefinitionMultimediaInterfaceTransmit0PixelClockExternal
            )
        ],
        1,
        0
    ),
    clock!("dsiTx_txesc", [RateClock::VideoOutput(3)], 0, 0),
    clock!("mipitx_dphy_txesc", [RateClock::VideoOutput(3)], 0, 0),
    clock!("hdmi_tx_mclk", [RateClock::System(63)], 0, 0),
    clock!("hdmi_tx_bclk", [RateClock::System(165)], 0, 0),
    clock!("hdmi_tx_sys", [RateClock::VideoOutput(0)], 0, 0),
];

impl Device {
    /// **Run the rated clock at no more than `maximum_hertz`**: the smallest divider that does, the
    /// clock gated while the divider moves so the device never sees a half-switched clock, and its
    /// enable bit as found. The parent's rate comes from the SYS window's bus words and the
    /// syscon's PLL2 words. Rates are bare `u64` hertz; the crate has no typed rate adapter.
    ///
    /// **Read-back, not proof of the store.** `Ok` reports the divider the word reads back after
    /// the two stores; it does not say the divider took. A window that drops writes or reads a
    /// different divider answers a rate above `maximum_hertz`; compare [`Rate::hertz`] with the
    /// request.
    ///
    /// # Errors
    ///
    /// [`Error::NoRatedClock`], [`Error::SystemWindowNotHeld`],
    /// [`Error::SystemControllerWindowNotHeld`], [`Error::ClockOutsideDomain`],
    /// [`Error::PhaseLockedLoop2ModeInvalid`], [`Error::PhaseLockedLoop2FeedbackDividerZero`] and
    /// [`Error::NoRateAtOrBelow`], checked in that order. The two PLL2 refusals arise only when
    /// `bus_root` selects PLL2. A PLL2 pre-divider of zero is not refused: it is read as 1. No
    /// refusal stores anything.
    ///
    /// # Examples
    ///
    /// ```
    /// use jh7110_clock_and_reset::{Device, Registers, WindowName};
    ///
    /// struct Zero;
    /// impl Registers for Zero {
    ///     fn is_held(&self, _window: WindowName) -> bool { true }
    ///     fn read(&mut self, _window: WindowName, _offset: u32) -> u32 { 0 }
    ///     fn write(&mut self, _window: WindowName, _offset: u32, _value: u32) {}
    /// }
    /// let rate = Device::at(0x1602_0000)
    ///     .expect("the microSD controller is in the table")
    ///     .set_rate(&mut Zero, 24_000_000)?;
    /// assert_eq!(rate.hertz(), 24_000_000);
    /// # Ok::<(), jh7110_clock_and_reset::Error>(())
    /// ```
    ///
    /// Name: ratified 2026-12-26 (calef, `jh7110_clock_and_reset#71`).
    pub fn set_rate(
        &self,
        registers: &mut impl Registers,
        maximum_hertz: u64,
    ) -> Result<Rate, Error> {
        let clock = self.rated_clock.ok_or(Error::NoRatedClock)?;
        if !registers.is_held(WindowName::System) {
            return Err(Error::SystemWindowNotHeld);
        }
        if !registers.is_held(WindowName::SystemController) {
            return Err(Error::SystemControllerWindowNotHeld);
        }
        let offset = SYSTEM
            .clock_offset(clock)
            .ok_or(Error::ClockOutsideDomain {
                clock: clock.index(),
            })?;
        let mut system = |clock| {
            SYSTEM
                .clock_offset(clock)
                .map(|offset| registers.read(WindowName::System, offset))
                .ok_or(Error::ClockOutsideDomain {
                    clock: clock.index(),
                })
        };
        let bus_root = system(SYSTEM_CLOCK_BUS_ROOT)?;
        let configuration_0 = system(SYSTEM_CLOCK_ADVANCED_EXTENSIBLE_INTERFACE_CONFIGURATION_0)?;
        let top_group = system(
            SYSTEM_CLOCK_SYSTEM_TOP_GROUP_ADVANCED_EXTENSIBLE_INTERFACE_ADVANCED_HIGH_PERFORMANCE_BUS,
        )?;
        let peripheral = system(SYSTEM_CLOCK_ADVANCED_PERIPHERAL_BUS_FUNCTION)?;
        let [
            phase_locked_loop_0,
            phase_locked_loop_1,
            phase_locked_loop_2,
        ] = PHASE_LOCKED_LOOP_2_WORDS.map(|o| registers.read(WindowName::SystemController, o));
        // With either fault the crate refuses rather than guessing a default rate.
        if bus_root & BUS_ROOT_SELECTS_PHASE_LOCKED_LOOP_2 != 0 {
            let word = phase_locked_loop_0;
            if (word & PHASE_LOCKED_LOOP_2_DACPD == 0) != (word & PHASE_LOCKED_LOOP_2_DSMPD == 0) {
                return Err(Error::PhaseLockedLoop2ModeInvalid { word });
            }
            if word & PHASE_LOCKED_LOOP_2_FEEDBACK_DIVIDER_MASK == 0 {
                return Err(Error::PhaseLockedLoop2FeedbackDividerZero { word });
            }
        }
        let parent_hertz = advanced_extensible_interface_configuration_0_hertz(
            &InterIntegratedCircuitClockWords {
                bus_root,
                advanced_extensible_interface_configuration_0: configuration_0,
                system_top_group_advanced_extensible_interface_advanced_high_performance_bus:
                    top_group,
                advanced_peripheral_bus_function: peripheral,
                phase_locked_loop_2_dacpd_dsmpd_and_feedback_divider_word: phase_locked_loop_0,
                phase_locked_loop_2_post_divider_1_word: phase_locked_loop_1,
                phase_locked_loop_2_pre_divider_word: phase_locked_loop_2,
            },
        );
        if parent_hertz / u64::from(MAXIMUM_SD_CARD_DIVIDER) > maximum_hertz {
            return Err(Error::NoRateAtOrBelow);
        }
        let before = registers.read(WindowName::System, offset);
        // The divider is at most `MAXIMUM_SD_CARD_DIVIDER`, well inside the 24-bit field, so the
        // refusal is never taken; it maps to the nearest refusal rather than a panic.
        let gated = ClockWord::from_bits(before & !CLOCK_ENABLE)
            .with_divider(sd_card_divider_for(parent_hertz, maximum_hertz))
            .map_err(|_| Error::NoRateAtOrBelow)?
            .to_bits();
        registers.write(WindowName::System, offset, gated);
        registers.write(WindowName::System, offset, gated | (before & CLOCK_ENABLE));
        let after = registers.read(WindowName::System, offset);
        Ok(Rate {
            before,
            after,
            parent_hertz,
            hertz: parent_hertz / u64::from(ClockWord::from_bits(after).divider().max(1)),
        })
    }
}
