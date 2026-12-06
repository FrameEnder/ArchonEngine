use binrw::binrw;

use crate::common::{HouseId, read_string, write_string};

#[binrw]
#[derive(Debug, Default, Clone)]
pub struct HousingEstateName {
    pub id: HouseId,

    #[brw(pad_size_to = 20)]
    #[br(count = 20)]
    #[br(map = read_string)]
    #[bw(map = write_string)]
    #[brw(pad_after = 4)]
    pub name: String,
}
