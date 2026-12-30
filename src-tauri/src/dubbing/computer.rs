//! Whether this computer can dub videos in a reasonable time.

const GIB: u64 = 1 << 30;
/// A 6 GB card reports a little less than 6 GiB of dedicated memory.
const CARD_MEMORY: u64 = 5 * GIB + GIB / 2;
/// Cards with at least this much dedicated memory keep the translation model in VRAM without slowing down.
const FAST_TRANSLATION_MEMORY: u64 = 11 * GIB;
/// Computers sold with 32 GB keep some of it for a built-in graphics chip.
const MEMORY: u64 = 28 * GIB;

/// PCI vendor IDs of supported graphics card makers.
const NVIDIA: u32 = 0x10DE;
const AMD: u32 = 0x1002;

/// Dedicated memory reported by a graphics adapter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Card {
    vendor: u32,
    memory: u64,
}

/// What the user should know before downloading. `None` when nothing speaks against it.
pub fn shortcoming() -> Option<String> {
    judge(card_memory(), memory())
}

/// True when the best supported graphics card has less than 11 GiB of dedicated memory.
/// Unreadable hardware is treated as not slow.
fn is_slow_translator(card: Option<u64>) -> bool {
    card.is_some_and(|card| card < FAST_TRANSLATION_MEMORY)
}

/// Whether the translation step is expected to take longer on this computer.
pub fn translates_slowly() -> bool {
    is_slow_translator(card_memory())
}

/// Dedicated memory of the largest supported graphics card, or `0` when none is present.
fn best_card(cards: impl IntoIterator<Item = Card>) -> u64 {
    cards.into_iter().filter(|card| matches!(card.vendor, NVIDIA | AMD)).map(|card| card.memory).max().unwrap_or(0)
}

/// `None` is what could not be found out, which is no reason to doubt the computer.
fn judge(card: Option<u64>, memory: Option<u64>) -> Option<String> {
    let shown = |bytes: u64| (bytes as f64 / GIB as f64).round();
    let mut found = Vec::new();
    if let Some(card) = card.filter(|&card| card < CARD_MEMORY) {
        found.push(if card < GIB {
            "không có card đồ họa NVIDIA hoặc AMD đủ bộ nhớ".to_owned()
        } else {
            format!("card đồ họa có {} GB bộ nhớ", shown(card))
        });
    }
    if let Some(memory) = memory.filter(|&memory| memory < MEMORY) {
        found.push(format!("có {} GB RAM", shown(memory)));
    }
    (!found.is_empty()).then(|| format!("Máy này {}. Làm video nên có card NVIDIA hoặc AMD từ 6 GB và 32 GB RAM, nên ở đây có thể rất chậm hoặc không chạy được.", found.join(", ")))
}

/// Dedicated memory of the largest NVIDIA or AMD graphics card.
#[cfg(windows)]
fn card_memory() -> Option<u64> {
    use windows::Win32::Graphics::Dxgi::{CreateDXGIFactory1, IDXGIFactory1};
    // SAFETY: plain calls without pointers of ours.
    let factory: IDXGIFactory1 = unsafe { CreateDXGIFactory1() }.ok()?;
    let adapters = (0..).map_while(|i| unsafe { factory.EnumAdapters1(i) }.ok());
    let cards = adapters
        .filter_map(|adapter| unsafe { adapter.GetDesc1() }.ok())
        .map(|about| Card { vendor: about.VendorId, memory: about.DedicatedVideoMemory as u64 });
    Some(best_card(cards))
}

#[cfg(windows)]
fn memory_status() -> Option<windows::Win32::System::SystemInformation::MEMORYSTATUSEX> {
    use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    let mut status = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
    // SAFETY: the structure is ours and says how large it is.
    unsafe { GlobalMemoryStatusEx(&mut status) }.ok()?;
    Some(status)
}

#[cfg(windows)]
fn memory() -> Option<u64> {
    memory_status().map(|status| status.ullTotalPhys)
}

/// Free physical RAM right now, in bytes. `None` when the OS could not report it.
#[cfg(windows)]
pub fn available_memory() -> Option<u64> {
    memory_status().map(|status| status.ullAvailPhys)
}

#[cfg(not(windows))]
fn card_memory() -> Option<u64> {
    None
}

#[cfg(not(windows))]
fn memory() -> Option<u64> {
    None
}

/// Free physical RAM right now, in bytes. `None` when the OS could not report it.
#[cfg(not(windows))]
pub fn available_memory() -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn judge_machine(cards: &[Card], ram: u64) -> Option<String> {
        judge(Some(best_card(cards.iter().copied())), Some(ram))
    }

    #[test]
    fn a_strong_or_unknown_computer_is_fine() {
        // A 12 GB NVIDIA card and a computer with 32 GB report these.
        assert_eq!(judge(Some(12_694_061_056), Some(33_397_000_000)), None);
        assert_eq!(judge(None, None), None);
    }

    #[test]
    fn a_weak_computer_is_told_what_is_missing() {
        let text = judge(Some(128 << 20), Some(16 * GIB)).unwrap();
        assert!(text.contains("không có card đồ họa NVIDIA hoặc AMD đủ bộ nhớ, có 16 GB RAM"), "{text}");
        assert!(text.contains("Làm video nên có card NVIDIA hoặc AMD từ 6 GB và 32 GB RAM"), "{text}");
        let small = judge(Some(4 * GIB), Some(64 * GIB)).unwrap();
        assert!(small.contains("card đồ họa có 4 GB bộ nhớ") && !small.contains("RAM."), "{small}");
    }

    #[test]
    fn supported_nvidia_and_amd_cards_from_6_gb_pass() {
        // 12 GB NVIDIA alongside an integrated AMD GPU and a duplicate adapter entry.
        let twelve_gb = [
            Card { vendor: AMD, memory: 485 << 20 },
            Card { vendor: NVIDIA, memory: 12_694_061_056 },
            Card { vendor: NVIDIA, memory: 12_694_061_056 },
        ];
        assert_eq!(best_card(twelve_gb), 12_694_061_056);
        assert_eq!(judge_machine(&twelve_gb, 33_397_000_000), None);

        // 6 GB NVIDIA (reporting slightly under 6 GiB) with 32 GB RAM.
        let six_gb = [Card { vendor: NVIDIA, memory: 5 * GIB + (800 << 20) }];
        assert_eq!(judge_machine(&six_gb, 32 * GIB), None);

        // 8 GB AMD discrete GPU alongside a 0.5 GB AMD integrated GPU, with 32 GB RAM.
        let eight_gb_amd = [
            Card { vendor: AMD, memory: 512 << 20 },
            Card { vendor: AMD, memory: 8 * GIB },
        ];
        assert_eq!(best_card(eight_gb_amd), 8 * GIB);
        assert_eq!(judge_machine(&eight_gb_amd, 32 * GIB), None);

        // 16 GB AMD discrete GPU alongside a 0.5 GB AMD integrated GPU, with 32 GB RAM.
        let sixteen_gb_amd = [
            Card { vendor: AMD, memory: 512 << 20 },
            Card { vendor: AMD, memory: 16 * GIB },
        ];
        assert_eq!(best_card(sixteen_gb_amd), 16 * GIB);
        assert_eq!(judge_machine(&sixteen_gb_amd, 32 * GIB), None);
    }

    #[test]
    fn small_integrated_or_underpowered_hardware_is_reported() {
        // Only an integrated AMD GPU with 485 MB.
        let igpu_only = [Card { vendor: AMD, memory: 485 << 20 }];
        let text = judge_machine(&igpu_only, 32 * GIB).unwrap();
        assert!(text.contains("không có card đồ họa NVIDIA hoặc AMD đủ bộ nhớ"), "{text}");
        assert!(!text.contains("có 32 GB RAM"), "{text}");

        // Exact 512 MiB integrated GPU must still be reported as lacking a capable card, not "1 GB".
        let half_gib = [Card { vendor: AMD, memory: 512 << 20 }];
        let text = judge_machine(&half_gib, 32 * GIB).unwrap();
        assert!(text.contains("không có card đồ họa NVIDIA hoặc AMD đủ bộ nhớ"), "{text}");
        assert!(!text.contains("1 GB"), "{text}");

        // 4 GB discrete card with 32 GB RAM.
        for vendor in [NVIDIA, AMD] {
            let text = judge_machine(&[Card { vendor, memory: 4 * GIB }], 32 * GIB).unwrap();
            assert!(text.contains("card đồ họa có 4 GB bộ nhớ"), "{text}");
            assert!(!text.contains("có 32 GB RAM"), "{text}");
        }

        // 8 GB AMD card with only 16 GB RAM: reports only RAM.
        let low_ram = judge_machine(&[Card { vendor: AMD, memory: 8 * GIB }], 16 * GIB).unwrap();
        assert!(low_ram.contains("Máy này có 16 GB RAM."), "{low_ram}");
        assert!(!low_ram.contains("không có card") && !low_ram.contains("card đồ họa có"), "{low_ram}");

        // Unsupported vendors are ignored.
        let other_vendor = [Card { vendor: 0x8086, memory: 16 * GIB }];
        assert_eq!(best_card(other_vendor), 0);
        assert!(judge_machine(&other_vendor, 32 * GIB).unwrap().contains("không có card đồ họa NVIDIA hoặc AMD đủ bộ nhớ"));
    }

    #[test]
    fn slow_translation_depends_only_on_vram_below_11_gib() {
        // 12 GB and 16 GB cards (NVIDIA or AMD) are not slow.
        assert!(!is_slow_translator(Some(best_card([Card { vendor: NVIDIA, memory: 12_694_061_056 }]))));
        assert!(!is_slow_translator(Some(best_card([
            Card { vendor: AMD, memory: 512 << 20 },
            Card { vendor: AMD, memory: 16 * GIB },
        ]))));

        // 6 GB, 8 GB, and missing cards are slow, regardless of vendor.
        assert!(is_slow_translator(Some(best_card([Card { vendor: NVIDIA, memory: 6 * GIB }]))));
        assert!(is_slow_translator(Some(best_card([Card { vendor: AMD, memory: 5 * GIB + (800 << 20) }]))));
        assert!(is_slow_translator(Some(best_card([
            Card { vendor: AMD, memory: 512 << 20 },
            Card { vendor: AMD, memory: 8 * GIB },
        ]))));
        assert!(is_slow_translator(Some(best_card([Card { vendor: NVIDIA, memory: 8 * GIB }]))));
        assert!(is_slow_translator(Some(best_card([]))));

        // Unreadable hardware is treated as not slow.
        assert!(!is_slow_translator(None));
    }

    #[test]
    #[ignore = "asks this computer"]
    fn real_computer() {
        println!("{:?} {:?} {:?}", card_memory(), memory(), shortcoming());
    }
}
