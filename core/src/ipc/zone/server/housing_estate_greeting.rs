use binrw::binrw;

use crate::common::{HouseId, read_string, write_string};

/// Contains the greeting text for a specific occupied plot.
#[binrw]
#[derive(Debug, Default, Clone)]
pub struct HousingEstateGreeting {
    pub id: HouseId,

    #[brw(pad_size_to = 192)]
    #[br(count = 192)]
    #[br(map = read_string)]
    #[bw(map = write_string)]
    #[brw(pad_after = 8)]
    pub greeting: String,
}
