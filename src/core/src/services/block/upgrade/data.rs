use crate::structs::upgrade::UpgradeSchema;

// The block changes of every game version, embedded from `data/block_upgrades`.
pub struct BlockUpgradeData;

impl BlockUpgradeData {
    // In the order the changes were made.
    const FILES: [&'static str; 38] = [
        include_str!("../../../../data/block_upgrades/0001_1.9.0_to_1.10.0.json"),
        include_str!("../../../../data/block_upgrades/0011_1.10.0_to_1.12.0.json"),
        include_str!("../../../../data/block_upgrades/0021_1.12.0_to_1.13.0.json"),
        include_str!("../../../../data/block_upgrades/0031_1.13.0_to_1.14.0.json"),
        include_str!("../../../../data/block_upgrades/0041_1.14.0_to_1.16.0.57_beta.json"),
        include_str!("../../../../data/block_upgrades/0051_1.16.0.57_beta_to_1.16.0.59_beta.json"),
        include_str!("../../../../data/block_upgrades/0061_1.16.0.59_beta_to_1.16.0.68_beta.json"),
        include_str!("../../../../data/block_upgrades/0071_1.16.0_to_1.16.100.json"),
        include_str!("../../../../data/block_upgrades/0081_1.16.200_to_1.16.210.json"),
        include_str!("../../../../data/block_upgrades/0091_1.17.10_to_1.17.30.json"),
        include_str!("../../../../data/block_upgrades/0101_1.17.30_to_1.17.40.json"),
        include_str!("../../../../data/block_upgrades/0111_1.18.0_to_1.18.10.json"),
        include_str!("../../../../data/block_upgrades/0121_1.18.10_to_1.18.20.27_beta.json"),
        include_str!("../../../../data/block_upgrades/0131_1.18.20.27_beta_to_1.18.30.json"),
        include_str!("../../../../data/block_upgrades/0141_1.18.30_to_1.19.0.34_beta.json"),
        include_str!("../../../../data/block_upgrades/0151_1.19.0.34_beta_to_1.19.20.json"),
        include_str!("../../../../data/block_upgrades/0161_1.19.50_to_1.19.60.26_beta.json"),
        include_str!("../../../../data/block_upgrades/0171_1.19.60_to_1.19.70.26_beta.json"),
        include_str!("../../../../data/block_upgrades/0181_1.19.70_to_1.19.80.24_beta.json"),
        include_str!("../../../../data/block_upgrades/0191_1.19.80.24_beta_to_1.20.0.23_beta.json"),
        include_str!("../../../../data/block_upgrades/0201_1.20.0.23_beta_to_1.20.10.24_beta.json"),
        include_str!("../../../../data/block_upgrades/0211_1.20.10.24_beta_to_1.20.20.23_beta.json"),
        include_str!("../../../../data/block_upgrades/0221_1.20.20.23_beta_to_1.20.30.22_beta.json"),
        include_str!("../../../../data/block_upgrades/0231_1.20.30.22_beta_to_1.20.40.24_beta.json"),
        include_str!("../../../../data/block_upgrades/0241_1.20.40.24_beta_to_1.20.50.23_beta.json"),
        include_str!("../../../../data/block_upgrades/0251_1.20.50.23_beta_to_1.20.60.26_beta.json"),
        include_str!("../../../../data/block_upgrades/0261_1.20.60.26_beta_to_1.20.70.24_beta.json"),
        include_str!("../../../../data/block_upgrades/0271_1.20.70.24_beta_to_1.20.80.24_beta.json"),
        include_str!("../../../../data/block_upgrades/0281_1.20.80.24_beta_to_1.21.0.25_beta.json"),
        include_str!("../../../../data/block_upgrades/0291_1.21.0.25_beta_to_1.21.20.24_beta.json"),
        include_str!("../../../../data/block_upgrades/0301_1.21.20.24_beta_to_1.21.30.24_beta.json"),
        include_str!("../../../../data/block_upgrades/0311_1.21.30.24_beta_to_1.21.40.25_beta.json"),
        include_str!("../../../../data/block_upgrades/0321_1.21.50.29_beta_to_1.21.60.28_beta.json"),
        include_str!("../../../../data/block_upgrades/0331_1.21.100.23_beta_to_1.21.110.26_beta.json"),
        include_str!("../../../../data/block_upgrades/0341_1.26.20_to_1.26.30.json"),
        include_str!("../../../../data/block_upgrades/0351_1.26.40_to_1.26.50.json"),
        include_str!("../../../../data/block_upgrades/0361_1.26.50_to_1.26.60.json"),
        include_str!("../../../../data/block_upgrades/0371_1.26.60_to_1.26.70.json"),
    ];

    // Every change, oldest first. A file that does not read is logged and left out.
    pub fn load() -> Vec<UpgradeSchema> {
        let read = |text: &&str| match serde_json::from_str(text) {
            Ok(schema) => Some(schema),
            Err(error) => {
                curia::error!("block upgrade data does not read", { error: error.to_string() });
                None
            }
        };
        Self::FILES.iter().filter_map(read).collect()
    }
}
