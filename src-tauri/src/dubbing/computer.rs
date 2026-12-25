//! Whether this computer can dub videos in a reasonable time.

const GIB: u64 = 1 << 30;
/// The translator takes 10.5 GB of a 12 GB card, which reports a little less than that.
const CARD_MEMORY: u64 = 11 * GIB;
/// Computers sold with 32 GB keep some of it for a built-in graphics chip.
const MEMORY: u64 = 28 * GIB;

/// What the user should know before downloading. `None` when nothing speaks against it.
pub fn shortcoming() -> Option<String> {
    judge(card_memory(), memory())
}

/// `None` is what could not be found out, which is no reason to doubt the computer.
fn judge(card: Option<u64>, memory: Option<u64>) -> Option<String> {
    let shown = |bytes: u64| (bytes as f64 / GIB as f64).round();
    let mut found = Vec::new();
    if let Some(card) = card.filter(|&card| card < CARD_MEMORY) {
        found.push(match shown(card) {
            0.0 => "không có card đồ họa NVIDIA".to_owned(),
            size => format!("card NVIDIA có {size} GB bộ nhớ"),
        });
    }
    if let Some(memory) = memory.filter(|&memory| memory < MEMORY) {
        found.push(format!("có {} GB RAM", shown(memory)));
    }
    (!found.is_empty()).then(|| format!("Máy này {}. Lồng tiếng cần card NVIDIA 12 GB và 32 GB RAM, nên ở đây có thể rất chậm hoặc không chạy được.", found.join(", ")))
}

/// NVIDIA's number among the makers of graphics cards.
#[cfg(windows)]
const NVIDIA: u32 = 0x10DE;

/// Memory of the best card from NVIDIA. Those of others cannot draw subtitles into a picture here.
#[cfg(windows)]
fn card_memory() -> Option<u64> {
    use windows::Win32::Graphics::Dxgi::{CreateDXGIFactory1, IDXGIFactory1};
    // SAFETY: plain calls without pointers of ours.
    let factory: IDXGIFactory1 = unsafe { CreateDXGIFactory1() }.ok()?;
    let cards = (0..).map_while(|i| unsafe { factory.EnumAdapters1(i) }.ok());
    Some(cards.filter_map(|card| unsafe { card.GetDesc1() }.ok()).filter(|about| about.VendorId == NVIDIA).map(|about| about.DedicatedVideoMemory as u64).max().unwrap_or(0))
}

#[cfg(windows)]
fn memory() -> Option<u64> {
    use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    let mut status = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
    // SAFETY: the structure is ours and says how large it is.
    unsafe { GlobalMemoryStatusEx(&mut status) }.ok()?;
    Some(status.ullTotalPhys)
}

#[cfg(not(windows))]
fn card_memory() -> Option<u64> {
    None
}

#[cfg(not(windows))]
fn memory() -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_strong_or_unknown_computer_is_fine() {
        // An RTX 3060 and a computer with 32 GB report these.
        assert_eq!(judge(Some(12_694_061_056), Some(33_397_000_000)), None);
        assert_eq!(judge(None, None), None);
    }

    #[test]
    fn a_weak_computer_is_told_what_is_missing() {
        let text = judge(Some(128 << 20), Some(16 * GIB)).unwrap();
        assert!(text.contains("không có card đồ họa NVIDIA, có 16 GB RAM"), "{text}");
        assert!(judge(Some(8 * GIB), Some(64 * GIB)).unwrap().contains("card NVIDIA có 8 GB"));
    }

    #[test]
    #[ignore = "asks this computer"]
    fn real_computer() {
        println!("{:?} {:?} {:?}", card_memory(), memory(), shortcoming());
    }
}
