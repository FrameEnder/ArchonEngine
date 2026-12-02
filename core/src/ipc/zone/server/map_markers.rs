use binrw::binrw;

use crate::common::HandlerId;

#[derive(Debug, Clone, Default)]
#[binrw]
#[brw(import{max_params: usize})]
pub struct MapMarkers {
    /// How many markers to update.
    marker_count: u32,

    /// Icons to set.
    #[br(count = max_params)]
    #[brw(pad_size_to = 4 * max_params)]
    icon_ids: Vec<u32>,

    /// The instance ID in the level.
    #[br(count = max_params)]
    #[brw(pad_size_to = 4 * max_params)]
    layout_ids: Vec<u32>,

    /// The event ID to update for, usually a quest ID.
    #[br(count = max_params)]
    #[brw(pad_size_to = 4 * max_params)]
    handler_ids: Vec<HandlerId>,

    /// Unknown (elevation?)
    // The packet is padded to 8 bytes: 2 after the two markers' (30 bytes), none after the four's (56), 4 after the
    // larger ones'.
    #[brw(pad_after = if max_params > 4 { 4 } else if max_params == 2 { 2 } else { 0 })] // empty
    #[br(count = max_params)]
    #[brw(pad_size_to = max_params)]
    unk: Vec<u8>,
}

impl MapMarkers {
    /// Markers as (icon, layout ID, handler ID), at most as many as the packet holds (`UpdateMapMarkers2` to `32`):
    /// retail's quest givers' markers (Bob's Chronofoil captures: the map icon, the issuer's layout ID, the quest's
    /// event ID, and 0.)
    pub fn new(markers: &[(u32, u32, u32)]) -> Self {
        Self {
            marker_count: markers.len() as u32,
            icon_ids: markers.iter().map(|x| x.0).collect(),
            layout_ids: markers.iter().map(|x| x.1).collect(),
            handler_ids: markers.iter().map(|x| HandlerId(x.2)).collect(),
            unk: vec![0; markers.len()],
        }
    }
}

#[cfg(test)]
mod tests {
    use binrw::BinWrite;
    use std::io::Cursor;

    use super::*;

    /// Retail's UpdateMapMarkers4 in Western Thanalan (Bob's Chronofoil capture da424662): four quests' markers.
    #[test]
    fn writes_as_retail() {
        let markers = MapMarkers::new(&[
            (71021, 4250530, 0x102DF),
            (71021, 4260190, 0x1035A),
            (71021, 4260199, 0x10362),
            (71021, 4260200, 0x10363),
        ]);
        let mut buffer = Cursor::new(Vec::new());
        markers
            .write_le_args(&mut buffer, binrw::args! { max_params: 4 })
            .unwrap();
        let retail = "040000006d1501006d1501006d1501006d150100a2db40005e0141006701410068014100df0201005a030100620301006303010000000000";
        let written: String = buffer
            .into_inner()
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        assert_eq!(written, retail);
    }

    /// Retail's 32-byte packet for one marker and for two (Bob's Chronofoil capture 1277d60a, 2026-12-02, game
    /// 2026.11.25: opcode 598, 52 times between ActorControlSelf 511 and 512 where no more than two quests were on
    /// offer; UpdateMapMarkers4 only ever held three or four.)
    #[test]
    fn two_markers_write_as_retail() {
        for (markers, retail) in [
            (
                vec![(71141, 4505860, 0x104BB)],
                "01000000e51501000000000004c1440000000000bb0401000000000000000000",
            ),
            (
                vec![(71141, 4330030, 0x103EF), (71141, 4497356, 0x10418)],
                "02000000e5150100e51501002e124200cc9f4400ef0301001804010000000000",
            ),
        ] {
            let mut buffer = Cursor::new(Vec::new());
            MapMarkers::new(&markers)
                .write_le_args(&mut buffer, binrw::args! { max_params: 2 })
                .unwrap();
            let written: String = buffer
                .into_inner()
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect();
            assert_eq!(written, retail);
        }
    }
}
