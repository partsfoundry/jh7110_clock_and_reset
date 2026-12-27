# Hardware evidence

Version 0.1.0-pre.5 (tag `v0.1.0-pre.5`, commit `bef6a0c`) has run on a VisionFive 2 (JH7110). The
check gated clocks 15 and 16 of the true random number generator (TRNG) and held its reset 3
asserted. `bring_up` of `ENTROPY_BRING_UP`
over the system top group (STG) window then answered `BringUp { steps_taken: 3, was_already_up: false }`. Both clock
words read `0x80000000` after the walk, the reset's status bit read released, and the TRNG then
gave 32 bytes.

Commit `0f8719bc` (after tag `v0.1.1`) ran on a VisionFive 2 (printed circuit board (PCB) revision
`0xb2`, U-Boot 2021.10, OpenSBI 1.2) on 2026-12-27 UTC, one run. The check gated each plan's clocks
and asserted its resets first, except the image signal processor (ISP) and display network-on-chip port, which it left as
the firmware had it. Plans are named as they are on `main` today.

| plan | bring up | tear down | bring up again |
|---|---|---|---|
| `GMAC0_BRING_UP` | 8 of 8 steps | 8 of 8 | 8 of 8 |
| `SD_IO_BRING_UP`, both slots | 3 of 3 each | not run | not run |
| `PCI_EXPRESS_SYSTEM_BRING_UP` | 2 of 2 | none exists | not run |
| `IMAGE_SIGNAL_PROCESSOR_SYSTEM_BRING_UP` | 6 of 6 | 5 of 5, see below | 6 of 6 |
| `VIDEO_OUTPUT_SYSTEM_BRING_UP` | 7 of 7 | 7 of 7 | 7 of 7 |
| `MIPI_CAMERA_SERIAL_INTERFACE_2_RECEIVER_BRING_UP` | 11 of 11 | 11 of 11 | 11 of 11 |
| `DISPLAY_CONTROLLER_BRING_UP` | 8 of 8 | 8 of 8 | 8 of 8 |

The ISP teardown figure is from a second run, also one run, of the five-step plan: it gates the
network-on-chip port's clock and leaves its reset released (see [BUGS](../README.md#bugs)).

Later on 2026-12-27 UTC, version 0.1.1 (tag `v0.1.1`), one run each, clocks gated and resets held
first:

- `SD_IO_BRING_UP`, both slots: not already up, and an embedded MultiMediaCard (eMMC) and a
  microSD card were then read.
- `GMAC0_BRING_UP`: 6 clocks and 2 resets, not already up, then a 1000 Mbit/s link and a Dynamic
  Host Configuration Protocol (DHCP) lease. The Ethernet driver in that build carried an unmerged
  patch.
- The two Peripheral Component Interconnect Express (PCIe) port plans of the top-group domain: 3 clocks and 6 resets each, then a configuration
  read on each port. `PCI_EXPRESS_SYSTEM_BRING_UP` found itself already up in that run. The kernel
  build carried an unmerged fix.

The same day, at commit `0f8719bc`, `clock_hertz` gave 49,500,000 Hz for `pwm_apb`, and a counter on
it measured 49,500,004 Hz. The display controller read chip model `0x8200`, revision `0x5720`. The
camera receiver's device configuration register (`DEVICE_CFG` in Linux's driver) read `0x84210044`,
which is its first word, below.

Every walk answered `was_already_up: false` or `was_already_down: false`, and the clock and reset
words read back in the state asked for. The check powered the ISP and video output (VOUT) domains through the PMU
(power management unit) first. All twelve ISP and VOUT clocks with no gate read bit 31 clear. The
first word of the camera receiver (`0x1980_0000`) then read `0x84210044`, and of the display
controller (`0x2940_0000`) `0x00000900`.
