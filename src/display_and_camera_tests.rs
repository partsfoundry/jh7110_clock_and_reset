//! The ISP and VOUT domains' host tests: their offsets and counts, their two device-tree
//! spellings in each tree, their addresses, and the order of their plans.

use super::*;

#[test]
fn the_image_signal_processing_domain_lands_where_linux_puts_it() {
    // Linux's `jh7110_isp_info`: reset assert 0x38, status 0x3c. The bindings end clocks at 14
    // and resets at 12.
    assert_eq!(
        IMAGE_SIGNAL_PROCESSOR
            .clock_offset(IMAGE_SIGNAL_PROCESSOR_CLOCK_DOMAIN_4_ADVANCED_PERIPHERAL_BUS_FUNCTION),
        Some(0x00)
    );
    assert_eq!(
        IMAGE_SIGNAL_PROCESSOR.clock_offset(IMAGE_SIGNAL_PROCESSOR_CLOCK_VIDEO_INPUT_SYSTEM),
        Some(0x1c)
    );
    assert_eq!(
        IMAGE_SIGNAL_PROCESSOR.clock_offset(
            IMAGE_SIGNAL_PROCESSOR_CLOCK_IMAGE_SIGNAL_PROCESSOR_VERSION_2_TOP_WRAPPER_C
        ),
        Some(0x34)
    );
    assert_eq!(
        IMAGE_SIGNAL_PROCESSOR.clock_offset(ClockId::new(13)),
        Some(0x34)
    );
    assert_eq!(IMAGE_SIGNAL_PROCESSOR.clock_offset(ClockId::new(14)), None);
    let reset = IMAGE_SIGNAL_PROCESSOR
        .reset_bit(IMAGE_SIGNAL_PROCESSOR_RESET_VIDEO_INPUT_SYSTEM)
        .expect("the ISP domain has 12 resets");
    assert_eq!(
        (reset.assert_offset, reset.status_offset, reset.mask),
        (0x38, 0x3c, 1 << 9)
    );
    assert_eq!(
        IMAGE_SIGNAL_PROCESSOR
            .reset_bit(ResetId::new(11))
            .expect("reset 11 is the last one")
            .mask,
        1 << 11
    );
    assert_eq!(IMAGE_SIGNAL_PROCESSOR.reset_bit(ResetId::new(12)), None);
}

#[test]
fn the_video_output_domain_lands_where_linux_puts_it() {
    // Linux's `jh7110_vout_info`: reset assert 0x48, status 0x4c. The bindings end clocks at 18
    // and resets at 12.
    assert_eq!(
        VIDEO_OUTPUT.clock_offset(VIDEO_OUTPUT_CLOCK_ADVANCED_PERIPHERAL_BUS),
        Some(0x00)
    );
    assert_eq!(
        VIDEO_OUTPUT
            .clock_offset(VIDEO_OUTPUT_CLOCK_MIPI_TRANSMIT_D_PHYSICAL_LAYER_DEVICE_TRANSMIT_ESCAPE),
        Some(0x38)
    );
    assert_eq!(
        VIDEO_OUTPUT
            .clock_offset(VIDEO_OUTPUT_CLOCK_HIGH_DEFINITION_MULTIMEDIA_INTERFACE_TRANSMIT_SYSTEM),
        Some(0x44)
    );
    assert_eq!(VIDEO_OUTPUT.clock_offset(ClockId::new(18)), None);
    let reset = VIDEO_OUTPUT
        .reset_bit(VIDEO_OUTPUT_RESET_DC8200_ADVANCED_EXTENSIBLE_INTERFACE)
        .expect("the VOUT domain has 12 resets");
    assert_eq!(
        (reset.assert_offset, reset.status_offset, reset.mask),
        (0x48, 0x4c, 1 << 0)
    );
    assert_eq!(
        VIDEO_OUTPUT
            .reset_bit(ResetId::new(11))
            .expect("reset 11 is the last one")
            .mask,
        1 << 11
    );
    assert_eq!(VIDEO_OUTPUT.reset_bit(ResetId::new(12)), None);
}

#[test]
fn the_imaging_plans_ungate_before_they_release_and_stay_in_their_domains() {
    let plan = MIPI_CAMERA_SERIAL_INTERFACE_RECEIVER_BRING_UP;
    assert_eq!(plan.steps().len(), 11);
    let first_reset = plan
        .steps()
        .iter()
        .position(|step| matches!(step, Step::DeassertReset(_)))
        .expect("the plan releases a reset");
    assert!(
        plan.steps()[..first_reset]
            .iter()
            .all(|step| matches!(step, Step::EnableClock(_)))
    );
    for step in plan.steps() {
        match step {
            Step::EnableClock(clock) => {
                assert!(IMAGE_SIGNAL_PROCESSOR.clock_offset(*clock).is_some());
            }
            Step::DeassertReset(reset) => {
                assert!(IMAGE_SIGNAL_PROCESSOR.reset_bit(*reset).is_some());
            }
            other => panic!("the CSI receiver has no {other:?}"),
        }
    }
}

#[test]
fn the_display_plan_ungates_before_it_releases_and_stays_in_its_domain() {
    let plan = DISPLAY_CONTROLLER_BRING_UP;
    assert_eq!(plan.steps().len(), 8);
    let first_reset = plan
        .steps()
        .iter()
        .position(|step| matches!(step, Step::DeassertReset(_)))
        .expect("the plan releases a reset");
    assert!(
        plan.steps()[..first_reset]
            .iter()
            .all(|step| matches!(step, Step::EnableClock(_)))
    );
    for step in plan.steps() {
        match step {
            Step::EnableClock(clock) => {
                assert!(VIDEO_OUTPUT.clock_offset(*clock).is_some());
            }
            Step::DeassertReset(reset) => {
                assert!(VIDEO_OUTPUT.reset_bit(*reset).is_some());
            }
            other => panic!("the display controller has no {other:?}"),
        }
    }
}

#[test]
fn the_system_half_of_each_imaging_plan_lands_in_the_system_domain() {
    let plans: [Plan<'static, System>; 2] = [
        IMAGE_SIGNAL_PROCESSOR_SYSTEM_BRING_UP,
        VIDEO_OUTPUT_SYSTEM_BRING_UP,
    ];
    for plan in plans {
        let first_reset = plan
            .steps()
            .iter()
            .position(|step| matches!(step, Step::DeassertReset(_)))
            .expect("the plan releases a reset");
        assert!(first_reset > 0);
        assert!(
            plan.steps()[..first_reset]
                .iter()
                .all(|step| matches!(step, Step::EnableClock(_)))
        );
        for step in plan.steps() {
            match step {
                Step::EnableClock(clock) => {
                    assert!(SYSTEM.clock_offset(*clock).is_some());
                }
                Step::DeassertReset(reset) => {
                    assert!(SYSTEM.reset_bit(*reset).is_some());
                }
                other => panic!("a system parent has no {other:?}"),
            }
        }
    }
}

/// A `reg` entry.
const fn region(base_physical_address: u64, size_bytes: u64) -> PhysicalRegion {
    PhysicalRegion {
        base_physical_address,
        size_bytes,
    }
}

/// A location no tree named, at `base` and `size_bytes` long.
const fn at<D>(base: u64, size_bytes: u64) -> WindowLocation<D> {
    WindowLocation {
        base_physical_address: base,
        size_bytes,
        from_tree: false,
        compatible: None,
        domain: PhantomData,
    }
}

#[test]
fn each_imaging_window_tries_the_upstream_tree_first_and_falls_back_to_its_base() {
    fn check<D>(window: &RegisterWindow<D>, upstream: &[u8], vendor: &[u8], base: u64) {
        let spellings = window.spellings();
        assert_eq!(spellings[0].compatible, upstream);
        assert_eq!(spellings[0].window, None);
        assert_eq!(spellings[1].compatible, vendor);
        assert_eq!(spellings[2].compatible, COMPATIBLE_VENDOR_RESET_GENERATOR);
        assert_eq!(window.base_physical_address(), base);
        assert_eq!(window.size_bytes(), 0x1_0000);
        let fallback = window.fallback();
        assert_eq!(fallback, at(base, 0x1_0000));
        assert_eq!(fallback.base_physical_address(), base);
        assert_eq!(fallback.size_bytes(), 0x1_0000);
        assert!(!fallback.is_from_tree());
        assert_eq!(fallback.compatible(), None);
    }
    check(
        &IMAGE_SIGNAL_PROCESSOR_WINDOW,
        COMPATIBLE_IMAGE_SIGNAL_PROCESSOR_CLOCK_AND_RESET_GENERATOR,
        COMPATIBLE_VENDOR_IMAGE_SIGNAL_PROCESSOR_CLOCK_GENERATOR,
        IMAGE_SIGNAL_PROCESSOR_BASE_PHYSICAL_ADDRESS,
    );
    check(
        &VIDEO_OUTPUT_WINDOW,
        COMPATIBLE_VIDEO_OUTPUT_CLOCK_AND_RESET_GENERATOR,
        COMPATIBLE_VENDOR_VIDEO_OUTPUT_CLOCK_GENERATOR,
        VIDEO_OUTPUT_BASE_PHYSICAL_ADDRESS,
    );
}

#[test]
fn the_vendor_imaging_windows_are_found_by_name_not_position() {
    // The vendor ISP and VOUT clock nodes each carry one window, named "isp" and "vout".
    let isp = IMAGE_SIGNAL_PROCESSOR_WINDOW
        .locate(
            &IMAGE_SIGNAL_PROCESSOR_WINDOW.spellings()[1],
            &[region(0x1981_0000, 0x1_0000)],
            Some(b"isp\0"),
        )
        .unwrap();
    assert_eq!(
        (isp.base_physical_address(), isp.compatible()),
        (
            IMAGE_SIGNAL_PROCESSOR_BASE_PHYSICAL_ADDRESS,
            Some(COMPATIBLE_VENDOR_IMAGE_SIGNAL_PROCESSOR_CLOCK_GENERATOR)
        )
    );
    let vout = VIDEO_OUTPUT_WINDOW
        .locate(
            &VIDEO_OUTPUT_WINDOW.spellings()[1],
            &[region(0x295c_0000, 0x1_0000)],
            Some(b"vout\0"),
        )
        .unwrap();
    assert_eq!(
        (vout.base_physical_address(), vout.compatible()),
        (
            VIDEO_OUTPUT_BASE_PHYSICAL_ADDRESS,
            Some(COMPATIBLE_VENDOR_VIDEO_OUTPUT_CLOCK_GENERATOR)
        )
    );
    // The vendor reset node carries all five windows, ISP and VOUT included.
    let regions = [
        region(SYSTEM_BASE_PHYSICAL_ADDRESS, SYSTEM_SIZE_BYTES),
        region(
            SYSTEM_TOP_GROUP_BASE_PHYSICAL_ADDRESS,
            SYSTEM_TOP_GROUP_SIZE_BYTES,
        ),
        region(ALWAYS_ON_BASE_PHYSICAL_ADDRESS, ALWAYS_ON_SIZE_BYTES),
        region(
            IMAGE_SIGNAL_PROCESSOR_BASE_PHYSICAL_ADDRESS,
            IMAGE_SIGNAL_PROCESSOR_SIZE_BYTES,
        ),
        region(VIDEO_OUTPUT_BASE_PHYSICAL_ADDRESS, VIDEO_OUTPUT_SIZE_BYTES),
    ];
    let names: &[u8] = b"syscrg\0stgcrg\0aoncrg\0ispcrg\0voutcrg\0";
    let isp_reset = IMAGE_SIGNAL_PROCESSOR_WINDOW
        .locate(
            &IMAGE_SIGNAL_PROCESSOR_WINDOW.spellings()[2],
            &regions,
            Some(names),
        )
        .unwrap();
    assert_eq!(
        (isp_reset.base_physical_address(), isp_reset.compatible()),
        (
            IMAGE_SIGNAL_PROCESSOR_BASE_PHYSICAL_ADDRESS,
            Some(COMPATIBLE_VENDOR_RESET_GENERATOR)
        )
    );
    let vout_reset = VIDEO_OUTPUT_WINDOW
        .locate(&VIDEO_OUTPUT_WINDOW.spellings()[2], &regions, Some(names))
        .unwrap();
    assert_eq!(
        (
            vout_reset.base_physical_address(),
            vout_reset.size_bytes(),
            vout_reset.compatible()
        ),
        (
            VIDEO_OUTPUT_BASE_PHYSICAL_ADDRESS,
            VIDEO_OUTPUT_SIZE_BYTES,
            Some(COMPATIBLE_VENDOR_RESET_GENERATOR)
        )
    );
}

#[test]
fn no_imaging_window_locates_by_another_windows_spelling() {
    fn check<D, E>(window: &RegisterWindow<D>, other: &RegisterWindow<E>) {
        for spelling in other.spellings() {
            // The names every spelling asks for, so only the spelling can be at fault.
            let names =
                Some(&b"sys\0stg\0aon\0isp\0vout\0syscrg\0stgcrg\0aoncrg\0ispcrg\0voutcrg\0"[..]);
            let regions = [region(0x1000_0000, 0x1_0000); 10];
            assert!(other.locate(spelling, &regions, names).is_ok());
            assert_eq!(
                window.locate(spelling, &regions, names),
                Err(Error::SpellingOfAnotherWindow)
            );
        }
    }
    check(&SYSTEM_WINDOW, &IMAGE_SIGNAL_PROCESSOR_WINDOW);
    check(&SYSTEM_WINDOW, &VIDEO_OUTPUT_WINDOW);
    check(&SYSTEM_TOP_GROUP_WINDOW, &IMAGE_SIGNAL_PROCESSOR_WINDOW);
    check(&SYSTEM_TOP_GROUP_WINDOW, &VIDEO_OUTPUT_WINDOW);
    check(&ALWAYS_ON_WINDOW, &IMAGE_SIGNAL_PROCESSOR_WINDOW);
    check(&ALWAYS_ON_WINDOW, &VIDEO_OUTPUT_WINDOW);
    check(&IMAGE_SIGNAL_PROCESSOR_WINDOW, &SYSTEM_WINDOW);
    check(&IMAGE_SIGNAL_PROCESSOR_WINDOW, &SYSTEM_TOP_GROUP_WINDOW);
    check(&IMAGE_SIGNAL_PROCESSOR_WINDOW, &ALWAYS_ON_WINDOW);
    check(&IMAGE_SIGNAL_PROCESSOR_WINDOW, &VIDEO_OUTPUT_WINDOW);
    check(&VIDEO_OUTPUT_WINDOW, &SYSTEM_WINDOW);
    check(&VIDEO_OUTPUT_WINDOW, &SYSTEM_TOP_GROUP_WINDOW);
    check(&VIDEO_OUTPUT_WINDOW, &ALWAYS_ON_WINDOW);
    check(&VIDEO_OUTPUT_WINDOW, &IMAGE_SIGNAL_PROCESSOR_WINDOW);
}

#[test]
fn the_imaging_windows_answer_with_their_published_physical_addresses() {
    let isp = IMAGE_SIGNAL_PROCESSOR_WINDOW.fallback();
    assert_eq!(
        IMAGE_SIGNAL_PROCESSOR
            .clock_physical_address(&isp, IMAGE_SIGNAL_PROCESSOR_CLOCK_VIDEO_INPUT_SYSTEM),
        Some(0x1981_001c)
    );
    assert_eq!(
        IMAGE_SIGNAL_PROCESSOR
            .reset_bit_physical_addresses(&isp, IMAGE_SIGNAL_PROCESSOR_RESET_VIDEO_INPUT_SYSTEM),
        Some(ResetBitPhysicalAddresses {
            assert_physical_address: 0x1981_0038,
            status_physical_address: 0x1981_003c,
            mask: 1 << 9,
        })
    );
    let vout = VIDEO_OUTPUT_WINDOW.fallback();
    assert_eq!(
        VIDEO_OUTPUT.clock_physical_address(
            &vout,
            VIDEO_OUTPUT_CLOCK_HIGH_DEFINITION_MULTIMEDIA_INTERFACE_TRANSMIT_SYSTEM
        ),
        Some(0x295c_0044)
    );
    assert_eq!(
        VIDEO_OUTPUT.reset_bit_physical_addresses(&vout, VIDEO_OUTPUT_RESET_HIGH_DEFINITION_MULTIMEDIA_INTERFACE_TRANSMIT_HIGH_DEFINITION_MULTIMEDIA_INTERFACE),
        Some(ResetBitPhysicalAddresses {
            assert_physical_address: 0x295c_0048,
            status_physical_address: 0x295c_004c,
            mask: 1 << 9,
        })
    );
}
