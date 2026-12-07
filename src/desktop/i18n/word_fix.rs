//! History's Add to vocabulary bar (select a misheard word, type its spelling)
//! in the languages whose tables live beside the main one.
//!
//! Not yet reviewed by native speakers, like their neighbouring tables.

pub(super) const FRENCH: &[(&str, &str)] = &[
    ("Add to vocabulary", "Ajouter au vocabulaire"),
    ("Added to vocabulary", "Ajouté au vocabulaire"),
    (
        "Type the correct spelling",
        "Saisissez la bonne orthographe",
    ),
    (
        "Use at most {} characters",
        "Utilisez {} caractères au maximum",
    ),
    ("The vocabulary is full", "Le vocabulaire est plein"),
    ("Already in the vocabulary", "Déjà dans le vocabulaire"),
    (
        "Couldn't add to the vocabulary: {}",
        "Impossible d'ajouter au vocabulaire : {}",
    ),
];

pub(super) const PORTUGUESE: &[(&str, &str)] = &[
    ("Add to vocabulary", "Adicionar ao vocabulário"),
    ("Added to vocabulary", "Adicionado ao vocabulário"),
    ("Type the correct spelling", "Digite a grafia correta"),
    ("Use at most {} characters", "Use no máximo {} caracteres"),
    ("The vocabulary is full", "O vocabulário está cheio"),
    ("Already in the vocabulary", "Já está no vocabulário"),
    (
        "Couldn't add to the vocabulary: {}",
        "Não foi possível adicionar ao vocabulário: {}",
    ),
];

pub(super) const RUSSIAN: &[(&str, &str)] = &[
    ("Add to vocabulary", "Добавить в словарь"),
    ("Added to vocabulary", "Добавлено в словарь"),
    ("Type the correct spelling", "Введите правильное написание"),
    ("Use at most {} characters", "Не более {} символов"),
    ("The vocabulary is full", "Словарь заполнен"),
    ("Already in the vocabulary", "Уже есть в словаре"),
    (
        "Couldn't add to the vocabulary: {}",
        "Не удалось добавить в словарь: {}",
    ),
];

pub(super) const HUNGARIAN: &[(&str, &str)] = &[
    ("Add to vocabulary", "Hozzáadás a szókincshez"),
    ("Added to vocabulary", "Hozzáadva a szókincshez"),
    ("Type the correct spelling", "Írd be a helyes írásmódot"),
    (
        "Use at most {} characters",
        "Legfeljebb {} karaktert használj",
    ),
    ("The vocabulary is full", "A szókincs megtelt"),
    ("Already in the vocabulary", "Már szerepel a szókincsben"),
    (
        "Couldn't add to the vocabulary: {}",
        "Nem sikerült hozzáadni a szókincshez: {}",
    ),
];

pub(super) const TURKISH: &[(&str, &str)] = &[
    ("Add to vocabulary", "Kelime dağarcığına ekle"),
    ("Added to vocabulary", "Kelime dağarcığına eklendi"),
    ("Type the correct spelling", "Doğru yazımı girin"),
    ("Use at most {} characters", "En fazla {} karakter kullanın"),
    ("The vocabulary is full", "Kelime dağarcığı dolu"),
    ("Already in the vocabulary", "Zaten kelime dağarcığında"),
    (
        "Couldn't add to the vocabulary: {}",
        "Kelime dağarcığına eklenemedi: {}",
    ),
];
