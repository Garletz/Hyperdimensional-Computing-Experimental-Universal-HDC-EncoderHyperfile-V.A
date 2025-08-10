use ndarray::Array1;
use rand::{Rng, SeedableRng};
// use rand::rngs::StdRng; // Unused import removed
use serde::{Deserialize, Serialize};
use crate::hdc::dictionary::HexDictionary;

/// Résultat de l'encodage HDC
#[derive(Serialize, Deserialize)]
pub struct HDCEncoding {
    pub content_vector: Vec<f32>,
    pub position_vector: Vec<f32>,
    pub pairs_vector: Vec<f32>,
    pub individual_pairs: Vec<Vec<f32>>, // Paires individuelles pour reconstruction
    pub hex_tokens: Vec<String>,
    pub original_size: usize,
}

/// Encodeur HDC pour convertir des données hex en vecteurs
pub struct HDCEncoder {
    dictionary: HexDictionary,
}

impl HDCEncoder {
    /// Crée un nouvel encodeur avec un dictionnaire
    pub fn new(seed: u64) -> Self {
        Self {
            dictionary: HexDictionary::new(seed),
        }
    }
    
    /// Encode une chaîne hexadécimale en vecteurs HDC
    pub fn encode(&self, hex_data: &str) -> Result<HDCEncoding, String> {
        // Valider que la chaîne hex est valide
        if !self.is_valid_hex(hex_data) {
            return Err("Chaîne hexadécimale invalide".to_string());
        }
        
        // Tokenizer la chaîne hex en tokens de 2 caractères
        let tokens = self.tokenize_hex(hex_data);
        
        // Générer les vecteurs de position
        let position_vectors = self.generate_position_vectors(tokens.len());
        
        // Encoder le vecteur de contenu (bundling de tous les tokens)
        let content_vector = self.encode_content_vector(&tokens)?;
        
        // Encoder le vecteur de position (bundling de toutes les positions)
        let position_vector = self.encode_position_vector(&position_vectors);
        
        // Encoder les vecteurs de paires (token * position pour chaque token)
        let (pairs_vector, individual_pairs) = self.encode_pairs_vector_with_individuals(&tokens, &position_vectors)?;
        
        Ok(HDCEncoding {
            content_vector: content_vector.to_vec(),
            position_vector: position_vector.to_vec(),
            pairs_vector: pairs_vector.to_vec(),
            individual_pairs: individual_pairs.into_iter().map(|v| v.to_vec()).collect(),
            hex_tokens: tokens,
            original_size: hex_data.len() / 2,
        })
    }
    
    /// Valide qu'une chaîne est un hexadécimal valide
    fn is_valid_hex(&self, hex: &str) -> bool {
        hex.len() % 2 == 0 && hex.chars().all(|c| c.is_ascii_hexdigit())
    }
    
    /// Tokenize une chaîne hex en tokens de 2 caractères
    fn tokenize_hex(&self, hex: &str) -> Vec<String> {
        let mut tokens = Vec::new();
        let chars: Vec<char> = hex.chars().collect();
        
        for i in (0..chars.len()).step_by(2) {
            if i + 1 < chars.len() {
                let token = format!("{}{}", chars[i], chars[i + 1]);
                tokens.push(token);
            }
        }
        
        tokens
    }
    
    /// Génère des vecteurs de position déterministes pour chaque token
    fn generate_position_vectors(&self, num_tokens: usize) -> Vec<Array1<f32>> {
        let mut position_vectors = Vec::new();
        
        for i in 0..num_tokens {
            let mut vector = Array1::<f32>::zeros(10000);
            
            // Seed déterministe basé sur la position et le seed de base
            let position_seed = 42u64.wrapping_add((i as u64).wrapping_mul(0x9E3779B9));
            let mut rng = rand::rngs::StdRng::seed_from_u64(position_seed);
            
            for j in 0..10000 {
                vector[j] = if rng.gen_bool(0.5) { 1.0 } else { -1.0 };
            }
            
            position_vectors.push(vector);
        }
        
        position_vectors
    }
    
    /// Encode le vecteur de contenu (bundling de tous les tokens)
    fn encode_content_vector(&self, tokens: &[String]) -> Result<Array1<f32>, String> {
        let mut content_vector = Array1::<f32>::zeros(10000);
        
        for token in tokens {
            if let Some(vector) = self.dictionary.get_vector(token) {
                // Bundling: addition de tous les vecteurs de tokens
                content_vector = content_vector + vector;
            } else {
                return Err(format!("Token invalide: {}", token));
            }
        }
        
        // Normalisation
        let norm = content_vector.dot(&content_vector).sqrt();
        if norm > 0.0 {
            content_vector = content_vector / norm;
        }
        
        Ok(content_vector)
    }
    
    /// Encode le vecteur de position (bundling de toutes les positions)
    fn encode_position_vector(&self, position_vectors: &[Array1<f32>]) -> Array1<f32> {
        let mut position_vector = Array1::<f32>::zeros(10000);
        
        for vector in position_vectors {
            position_vector = position_vector + vector;
        }
        
        // Normalisation
        let norm = position_vector.dot(&position_vector).sqrt();
        if norm > 0.0 {
            position_vector = position_vector / norm;
        }
        
        position_vector
    }
    
    /// Encode les vecteurs de paires (token * position pour chaque token)
    // Méthode temporairement désactivée (dead code warning fix)
    #[allow(dead_code)]
    fn encode_pairs_vector(&self, tokens: &[String], position_vectors: &[Array1<f32>]) -> Result<Array1<f32>, String> {
        let mut pairs_vector = Array1::<f32>::zeros(10000);
        
        for (i, token) in tokens.iter().enumerate() {
            if let Some(token_vector) = self.dictionary.get_vector(token) {
                let position_vector = &position_vectors[i];
                
                // Binding: multiplication élément par élément
                let pair_vector = token_vector * position_vector;
                pairs_vector = pairs_vector + pair_vector;
            } else {
                return Err(format!("Token invalide: {}", token));
            }
        }
        
        // Normalisation
        let norm = pairs_vector.dot(&pairs_vector).sqrt();
        if norm > 0.0 {
            pairs_vector = pairs_vector / norm;
        }
        
        Ok(pairs_vector)
    }
    
    /// Encode les vecteurs de paires avec stockage des paires individuelles pour reconstruction
    fn encode_pairs_vector_with_individuals(&self, tokens: &[String], position_vectors: &[Array1<f32>]) -> Result<(Array1<f32>, Vec<Array1<f32>>), String> {
        let mut pairs_vector = Array1::<f32>::zeros(10000);
        let mut individual_pairs = Vec::new();
        
        for (i, token) in tokens.iter().enumerate() {
            if let Some(token_vector) = self.dictionary.get_vector(token) {
                let position_vector = &position_vectors[i];
                
                // Binding: multiplication élément par élément (HDC binding)
                let pair_vector = token_vector * position_vector;
                pairs_vector = pairs_vector + &pair_vector;
                
                // Stocker la paire individuelle pour reconstruction
                individual_pairs.push(pair_vector);
            } else {
                return Err(format!("Token invalide: {}", token));
            }
        }
        
        // Normalisation du vecteur global
        let norm = pairs_vector.dot(&pairs_vector).sqrt();
        if norm > 0.0 {
            pairs_vector = pairs_vector / norm;
        }
        
        Ok((pairs_vector, individual_pairs))
    }
    
    /// Décode un vecteur HDC en tokens hex en utilisant HDC unbinding
    pub fn decode_from_individual_pairs(&self, individual_pairs: &[Array1<f32>], original_tokens_count: usize) -> Result<Vec<String>, String> {
        let mut recovered_tokens = Vec::new();
        
        // Générer les mêmes vecteurs de position que lors de l'encodage
        let position_vectors = self.generate_position_vectors(original_tokens_count);
        
        for (i, pair_vector) in individual_pairs.iter().enumerate() {
            if i >= position_vectors.len() {
                break;
            }
            
            let position_vector = &position_vectors[i];
            
            // HDC unbinding: pair_vector * position_vector (multiplication élément par élément)
            // Cela devrait récupérer le vecteur de token original
            let recovered_vector = pair_vector * position_vector;
            
            // Trouver le token le plus similaire dans le dictionnaire
            if let Some((token, similarity)) = self.dictionary.find_most_similar(&recovered_vector) {
                // Seuil de similarité pour éviter les faux positifs
                if similarity > 0.3 {
                    recovered_tokens.push(token);
                } else {
                    // Token non reconnu, utiliser un placeholder
                    recovered_tokens.push("??".to_string());
                }
            } else {
                recovered_tokens.push("??".to_string());
            }
        }
        
        Ok(recovered_tokens)
    }

    /// Reconstruction HDC pure : utilise seulement les 3 vecteurs bundlés (comme le projet Python de référence)
    pub fn decode_pure_hdc(
        &self,
        _content_vector: &[f32],
        _position_vector: &[f32], 
        pairs_vector: &[f32],
        original_tokens_count: usize
    ) -> Result<Vec<String>, String> {
        let mut recovered_tokens = Vec::new();
        
        // Générer les mêmes vecteurs de position que lors de l'encodage
        let position_vectors = self.generate_position_vectors(original_tokens_count);
        
        // Convertir les vecteurs en Array1 pour les opérations
        let pairs_array = Array1::from_vec(pairs_vector.to_vec());
        
        // Pour chaque position, faire l'HDC unbinding sur le vecteur bundlé
        for i in 0..original_tokens_count {
            if i >= position_vectors.len() {
                break;
            }
            
            let position_vector = &position_vectors[i];
            
            // HDC unbinding pur : pairs_bundled * position_vector
            // Cela récupère le token à cette position depuis le vecteur bundlé
            let recovered_vector = &pairs_array * position_vector;
            
            // Trouver le token le plus similaire dans le dictionnaire
            if let Some((token, similarity)) = self.dictionary.find_most_similar(&recovered_vector) {
                // Seuil de similarité pour la reconstruction HDC pure
                if similarity > 0.5 {  // Seuil plus élevé car reconstruction plus difficile
                    recovered_tokens.push(token);
                } else {
                    // Token non reconnu avec confiance suffisante
                    recovered_tokens.push("??".to_string());
                }
            } else {
                recovered_tokens.push("??".to_string());
            }
        }
        
        Ok(recovered_tokens)
    }
    
    /// Décode un vecteur HDC en tokens hex (méthode legacy)
    pub fn decode(&self, _content_vector: &Array1<f32>, _position_vector: &Array1<f32>, _pairs_vector: &Array1<f32>) -> Result<Vec<String>, String> {
        // Cette méthode est conservée pour compatibilité mais n'est plus recommandée
        // Utiliser decode_from_individual_pairs() à la place
        Err("Utilisez decode_from_individual_pairs() pour la reconstruction HDC".to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_hex_validation() {
        let encoder = HDCEncoder::new(42);
        
        assert!(encoder.is_valid_hex("48656C6C6F")); // "Hello" en hex
        assert!(!encoder.is_valid_hex("48656C6C")); // Longueur impaire
        assert!(!encoder.is_valid_hex("48656C6G")); // Caractère invalide
    }
    
    #[test]
    fn test_hex_tokenization() {
        let encoder = HDCEncoder::new(42);
        let tokens = encoder.tokenize_hex("48656C6C6F");
        
        assert_eq!(tokens, vec!["48", "65", "6C", "6C", "6F"]);
    }
    
    #[test]
    fn test_hdc_encoding() {
        let encoder = HDCEncoder::new(42);
        let result = encoder.encode("48656C6C6F");
        
        assert!(result.is_ok());
        
        let encoding = result.unwrap();
        assert_eq!(encoding.hex_tokens, vec!["48", "65", "6C", "6C", "6F"]);
        assert_eq!(encoding.original_size, 5);
        assert_eq!(encoding.content_vector.len(), 10000);
        assert_eq!(encoding.position_vector.len(), 10000);
        assert_eq!(encoding.pairs_vector.len(), 10000);
    }
}
