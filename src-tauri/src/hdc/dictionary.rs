use ndarray::{Array1, Array2};
use rand::{Rng, SeedableRng};
use rand::rngs::StdRng;

/// Dictionnaire HDC pour les tokens hexadécimaux
/// Mappe chaque token hex (00-FF) à un vecteur bipolaire de 10,000 dimensions
pub struct HexDictionary {
    /// Matrice des vecteurs : [256 tokens x 10,000 dimensions]
    vectors: Array2<f32>,
    /// Liste des tokens hex (00, 01, ..., FE, FF)
    tokens: Vec<String>,
}

impl HexDictionary {
    /// Crée un nouveau dictionnaire avec des vecteurs bipolaires déterministes
    pub fn new(seed: u64) -> Self {
        let mut rng = StdRng::seed_from_u64(seed);
        let mut vectors = Array2::zeros((256, 10000));
        
        // Générer des vecteurs bipolaires (±1) pour chaque token hex
        for i in 0..256 {
            for j in 0..10000 {
                vectors[[i, j]] = if rng.gen_bool(0.5) { 1.0 } else { -1.0 };
            }
        }
        
        // Générer les tokens hex (00-FF)
        let tokens: Vec<String> = (0..256)
            .map(|i| format!("{:02X}", i))
            .collect();
        
        Self { vectors, tokens }
    }
    
    /// Obtient le vecteur associé à un token hex
    pub fn get_vector(&self, token: &str) -> Option<Array1<f32>> {
        if let Some(index) = self.tokens.iter().position(|t| t == token) {
            Some(self.vectors.row(index).to_owned())
        } else {
            None
        }
    }
    
    /// Obtient tous les tokens disponibles
    pub fn get_tokens(&self) -> &[String] {
        &self.tokens
    }
    
    /// Trouve le token le plus similaire à un vecteur donné
    pub fn find_most_similar(&self, target_vector: &Array1<f32>) -> Option<(String, f32)> {
        let mut best_similarity = -1.0;
        let mut best_token = None;
        
        for (i, token) in self.tokens.iter().enumerate() {
            let vector = self.vectors.row(i);
            let similarity = cosine_similarity(target_vector, &vector.to_owned());
            
            if similarity > best_similarity {
                best_similarity = similarity;
                best_token = Some(token.clone());
            }
        }
        
        best_token.map(|token| (token, best_similarity))
    }
}

/// Calcule la similarité cosinus entre deux vecteurs
fn cosine_similarity(a: &Array1<f32>, b: &Array1<f32>) -> f32 {
    let dot_product = a.dot(b);
    let norm_a = a.dot(a).sqrt();
    let norm_b = b.dot(b).sqrt();
    
    if norm_a == 0.0 || norm_b == 0.0 {
        0.0
    } else {
        dot_product / (norm_a * norm_b)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hex_dictionary_creation() {
        let dict = HexDictionary::new(42);
        assert_eq!(dict.get_tokens().len(), 256);
        assert_eq!(dict.get_tokens()[0], "00");
        assert_eq!(dict.get_tokens()[255], "FF");
    }
}
