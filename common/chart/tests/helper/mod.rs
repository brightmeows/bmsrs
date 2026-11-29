use bmsrs_chart::{Chart, ChartData, ChartHints, ChartInfo, Event, SongInfo};

pub fn make_test_chart(events: Vec<Event<()>>) -> Chart {
    let data = ChartData::new(120.0, 240, events, vec![])
        .unwrap()
        .with_hints(ChartHints { judge_multiplier: Some(1.0), life_multiplier: Some(1.0), ..ChartHints::default() })
        .unwrap();
    Chart::new(SongInfo::default(), ChartInfo::default(), data).unwrap()
}
