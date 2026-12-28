use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

/// Kategori dagangan (`tbm_categories`); dinonaktifkan, bukan dihapus, bila dipakai lapak (AT-09).
#[model(table = "tbm_categories")]
pub struct Category {
    pub id: u64,
    pub name: String,
    pub slug: String,
    pub icon_path: Option<String>,
    #[default]
    pub sort_order: i16,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
}

#[factory(Category)]
pub struct CategoryFactory;

impl CategoryFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Category> {
        let suffix = fake.unique().number(1..=9_999_999);

        create!(Category {
            name: format!("Kategori {suffix}"),
            slug: format!("kategori-{suffix}"),
        })
    }
}
