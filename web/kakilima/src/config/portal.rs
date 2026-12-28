use laravel::config::Section;

/// Admin portal settings (PLAN-01 §6, §8.1).
#[derive(Debug, Clone, Section)]
pub struct Portal {
    /// `{play_store_url}` in the W04/W05 WhatsApp message: the merchant app's Play Store page.
    #[env(
        "PLAY_STORE_MERCHANT_URL",
        default = "https://play.google.com/store/apps/details?id=id.kakilima.merchant"
    )]
    pub play_store_merchant_url: String,
}
