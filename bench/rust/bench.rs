//! The twin of `bench/main.blood` in the Blood port: `bench WORKLOAD TIMES`.
#![allow(clippy::all, clippy::pedantic, clippy::print_stdout, missing_docs, clippy::unwrap_used)]

use pocket_voice_recorder::download::FetchOptions;
use pocket_voice_recorder::protocol::{Message, split_messages};
use pocket_voice_recorder::repair::remove_duplicates;
use pocket_voice_recorder::sim::{SimulatedPocket, mp3_audio};
use pocket_voice_recorder::store::{Store, Via, sha256_hex};
use pocket_voice_recorder::sync::{Plan, Selection, download_each, list_recordings};
use pocket_voice_recorder::{Recording, RecordingId, SessionKey, Timing};

const REPLIES: [&str; 16] = [
    "MCU&SK&OK", "MCU&BAT&82", "MCU&FW&1.8.9", "MCU&SPA&59600&61032", "MCU&STE&0", "MCU&USB&0", "MCU&REC&SECEN", "MCU&T&OK",
    "MCU&DIRS&2026-12-01", "MCU&DIRS_SUM&2", "MCU&F&2026-12-01&20261201093000&3600", "MCU&F&2026-12-01&20261201103000&61", "MCU&U&14400000", "MCU&STA&20261207120000", "MCU&STO", "MCU&WHAT&IS&THIS",
];

fn parse_messages(times: u64) -> String {
    let (first, second) = (REPLIES[..8].concat(), REPLIES[8..].concat());
    let (mut parts, mut unknown) = (0u64, 0u64);
    for _ in 0..times {
        for text in [&first, &second] {
            for part in split_messages(std::hint::black_box(text)) {
                parts += 1;
                if matches!(std::hint::black_box(Message::parse(part)), Message::Other(..)) { unknown += 1 }
            }
        }
    }
    format!("{parts} parts, {unknown} unknown")
}

fn doubled_audio() -> Vec<u8> {
    let clean = mp3_audio(3600);
    let mut data = Vec::new();
    for block in clean.chunks(4096) {
        data.extend_from_slice(block);
        if block.len() == 4096 { data.extend_from_slice(&block[4096 - 192..]) }
    }
    data
}

fn repair_audio(times: u64) -> String {
    let data = doubled_audio();
    let mut told = "nothing".to_owned();
    for _ in 0..times {
        let repair = remove_duplicates(std::hint::black_box(&data));
        told = format!("{} bytes, {} removed, {} left", repair.data.len(), repair.removed, repair.unrepaired);
    }
    told
}

fn hash_audio(times: u64) -> String {
    let data = mp3_audio(3600);
    let mut told = "nothing".to_owned();
    for _ in 0..times { told = sha256_hex(std::hint::black_box(&data)) }
    told
}

fn plan_with_store(times: u64) -> String {
    let listed: Vec<Recording> = (0..100)
        .map(|i| Recording {
            id: RecordingId::new(format!("2026-01-{:02}", i / 50 + 1).try_into().unwrap(), format!("202601{:02}0930{:02}", i / 50 + 1, i % 50).try_into().unwrap()),
            duration_s: 1,
        })
        .collect();
    let audio = mp3_audio(1);
    let folder = tempfile::tempdir().unwrap();
    let store = Store::new(folder.path());
    for recording in &listed { store.save(recording, &audio, true, Via::Ble).unwrap(); }
    let mut told = "nothing".to_owned();
    for _ in 0..times {
        let plan = Plan::new(&store, listed.clone(), &Selection::default());
        told = format!("{} to download, {} here", plan.todo.len(), plan.existing.len());
    }
    told
}

async fn sync_device(times: u64) -> String {
    let mut device = SimulatedPocket::new();
    for i in 0..20 { device = device.with_recording("2026-01-01", &format!("202601010930{i:02}"), 120) }
    let key: SessionKey = SimulatedPocket::KEY.parse().unwrap();
    let address = SimulatedPocket::ADDRESS;
    let mut told = "nothing".to_owned();
    for _ in 0..times {
        let folder = tempfile::tempdir().unwrap();
        let store = Store::new(folder.path());
        let listed = list_recordings(&device, address, &key, &Timing::default()).await.unwrap();
        let plan = Plan::new(&store, listed, &Selection::default());
        let report = download_each(&device, address, &key, &store, &plan.todo, &FetchOptions::default(), |_| {}).await.unwrap();
        told = format!("{} saved, {} failed, {}", report.saved.len(), report.failed.len(), report.saved[19].sidecar.sha256);
    }
    told
}

fn main() {
    let mut args = std::env::args().skip(1);
    let what = args.next().unwrap_or_default();
    let times: u64 = args.next().map_or(1, |n| n.parse().unwrap());
    let result = match what.as_str() {
        "parse" => parse_messages(times),
        "repair" => repair_audio(times),
        "sha256" => hash_audio(times),
        "plan" => plan_with_store(times),
        "sync" => tokio::runtime::Builder::new_current_thread().enable_all().start_paused(true).build().unwrap().block_on(sync_device(times)),
        _ => panic!("usage: bench parse|repair|sha256|plan|sync TIMES"),
    };
    println!("{what} {times} {result}");
}
