use sluice_update::UpdateOffer;

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct UpdateOfferView {
    pub version: String,
    pub page_url: String,
    pub asset_name: String,
    pub asset_url: String,
    pub sums_url: String,
}

impl UpdateOfferView {
    #[must_use]
    pub fn of(offer: UpdateOffer) -> Self {
        Self {
            version: offer.version,
            page_url: offer.page_url,
            asset_name: offer.asset_name,
            asset_url: offer.asset_url,
            sums_url: offer.sums_url,
        }
    }

    #[must_use]
    pub fn offer(self) -> UpdateOffer {
        UpdateOffer {
            version: self.version,
            page_url: self.page_url,
            asset_name: self.asset_name,
            asset_url: self.asset_url,
            sums_url: self.sums_url,
        }
    }
}
