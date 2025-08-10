use serde::{Deserialize, Serialize};

/// Résultat de la conversion de fichier
#[derive(Serialize, Deserialize)]
pub struct FileConversionResult {
    pub hex_data: String,
    pub file_size: usize,
    pub file_name: String,
}

/// Convertisseur de fichiers binaires en hexadécimal
pub struct FileConverter;

impl FileConverter {
    /// Convertit des données binaires en chaîne hexadécimale
    pub fn bytes_to_hex(bytes: &[u8]) -> String {
        bytes.iter()
            .map(|byte| format!("{:02X}", byte))
            .collect()
    }
    
    /// Convertit une chaîne hexadécimale en données binaires
    pub fn hex_to_bytes(hex: &str) -> Result<Vec<u8>, String> {
        if hex.len() % 2 != 0 {
            return Err("Longueur hexadécimale impaire".to_string());
        }
        
        let mut bytes = Vec::new();
        let chars: Vec<char> = hex.chars().collect();
        
        for i in (0..chars.len()).step_by(2) {
            let high_nibble = chars[i].to_digit(16)
                .ok_or_else(|| format!("Caractère hex invalide: {}", chars[i]))?;
            let low_nibble = chars[i + 1].to_digit(16)
                .ok_or_else(|| format!("Caractère hex invalide: {}", chars[i + 1]))?;
            
            let byte = (high_nibble << 4) | low_nibble;
            bytes.push(byte as u8);
        }
        
        Ok(bytes)
    }
    
    /// Traite un fichier complet et retourne les informations de conversion
    pub fn process_file(file_data: &[u8], file_name: &str) -> FileConversionResult {
        let hex_data = Self::bytes_to_hex(file_data);
        
        FileConversionResult {
            hex_data,
            file_size: file_data.len(),
            file_name: file_name.to_string(),
        }
    }
    
    /// Valide qu'une chaîne hexadécimale peut être convertie en bytes
    pub fn validate_hex(hex: &str) -> bool {
        hex.len() % 2 == 0 && hex.chars().all(|c| c.is_ascii_hexdigit())
    }
    
    /// Calcule la taille approximative du fichier à partir de l'hex
    pub fn estimate_file_size(hex: &str) -> usize {
        hex.len() / 2
    }
    
    /// Génère un résumé des statistiques de conversion
    pub fn generate_stats(hex_data: &str) -> ConversionStats {
        let original_size = hex_data.len() / 2;
        let hex_size = hex_data.len();
        
        ConversionStats {
            original_bytes: original_size,
            hex_characters: hex_size,
            compression_ratio: hex_size as f64 / original_size as f64,
            unique_tokens: Self::count_unique_tokens(hex_data),
        }
    }
    
    /// Compte le nombre de tokens hex uniques
    fn count_unique_tokens(hex: &str) -> usize {
        let mut tokens = std::collections::HashSet::new();
        let chars: Vec<char> = hex.chars().collect();
        
        for i in (0..chars.len()).step_by(2) {
            if i + 1 < chars.len() {
                let token = format!("{}{}", chars[i], chars[i + 1]);
                tokens.insert(token);
            }
        }
        
        tokens.len()
    }
}

/// Statistiques de conversion
#[derive(Serialize, Deserialize)]
pub struct ConversionStats {
    pub original_bytes: usize,
    pub hex_characters: usize,
    pub compression_ratio: f64,
    pub unique_tokens: usize,
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_bytes_to_hex() {
        let bytes = vec![72, 101, 108, 108, 111]; // "Hello"
        let hex = FileConverter::bytes_to_hex(&bytes);
        assert_eq!(hex, "48656C6C6F");
    }
    
    #[test]
    fn test_hex_to_bytes() {
        let hex = "48656C6C6F";
        let bytes = FileConverter::hex_to_bytes(hex).unwrap();
        assert_eq!(bytes, vec![72, 101, 108, 108, 111]);
    }
    
    #[test]
    fn test_hex_validation() {
        assert!(FileConverter::validate_hex("48656C6C6F"));
        assert!(!FileConverter::validate_hex("48656C6C")); // Longueur impaire
        assert!(!FileConverter::validate_hex("48656C6G")); // Caractère invalide
    }
    
    #[test]
    fn test_file_processing() {
        let file_data = b"Hello, World!";
        let result = FileConverter::process_file(file_data, "test.txt");
        
        assert_eq!(result.file_name, "test.txt");
        assert_eq!(result.file_size, 13);
        assert_eq!(result.hex_data, "48656C6C6F2C20576F726C6421");
    }
    
    #[test]
    fn test_conversion_stats() {
        let hex_data = "48656C6C6F2C20576F726C6421";
        let stats = FileConverter::generate_stats(hex_data);
        
        assert_eq!(stats.original_bytes, 13);
        assert_eq!(stats.hex_characters, 26);
        assert_eq!(stats.unique_tokens, 8); // 48, 65, 6C, 6F, 2C, 20, 72, 64, 21
    }
}

