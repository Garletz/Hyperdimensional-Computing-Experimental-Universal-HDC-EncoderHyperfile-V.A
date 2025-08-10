use std::fs::File;
use std::io::{Write, BufWriter};
use std::path::Path;
use serde::{Deserialize, Serialize};

/// En-tête NumPy .npy
const NPY_MAGIC: &[u8] = b"\x93NUMPY";
const NPY_VERSION: &[u8] = b"\x01\x00";

/// Structure pour les métadonnées NumPy
#[derive(Serialize, Deserialize)]
pub struct NumpyMetadata {
    pub shape: Vec<usize>,
    pub fortran_order: bool,
    pub dtype: String,
}

/// Gestionnaire de stockage NumPy
pub struct NumpyStorage;

impl NumpyStorage {
    /// Sauvegarde un vecteur en format .npy
    pub fn save_vector(filename: &str, data: &[f32], shape: &[usize]) -> Result<(), String> {
        let path = Path::new(filename);
        let file = File::create(path)
            .map_err(|e| format!("Erreur création fichier: {}", e))?;
        
        let mut writer = BufWriter::new(file);
        
        // Écrire l'en-tête NumPy
        Self::write_numpy_header(&mut writer, shape, "<f4")?;
        
        // Écrire les données
        let bytes = unsafe {
            std::slice::from_raw_parts(
                data.as_ptr() as *const u8,
                data.len() * std::mem::size_of::<f32>()
            )
        };
        
        writer.write_all(bytes)
            .map_err(|e| format!("Erreur écriture données: {}", e))?;
        
        Ok(())
    }
    
    /// Écrit l'en-tête NumPy au format correct (dictionnaire Python littéral)
    fn write_numpy_header<W: Write>(
        writer: &mut W, 
        shape: &[usize], 
        dtype: &str
    ) -> Result<(), String> {
        // Magic string
        writer.write_all(NPY_MAGIC)
            .map_err(|e| format!("Erreur écriture magic: {}", e))?;
        
        // Version
        writer.write_all(NPY_VERSION)
            .map_err(|e| format!("Erreur écriture version: {}", e))?;
        
        // Construire l'en-tête au format Python dict (pas JSON!)
        let shape_str = if shape.len() == 1 {
            format!("({},)", shape[0])
        } else {
            format!("({})", shape.iter().map(|s| s.to_string()).collect::<Vec<_>>().join(", "))
        };
        
        let header_str = format!(
            "{{'descr': '{}', 'fortran_order': False, 'shape': {}, }}",
            dtype, shape_str
        );
        
        // Calculer la taille de l'en-tête selon la spec NumPy v1.0
        // Format: magic(6) + version(2) + header_len(2) + header_dict + padding + '\n'
        // IMPORTANT: Le padding doit venir AVANT le '\n' pour éviter l'indentation
        
        let dict_size = header_str.len();
        let min_size = dict_size + 1; // dict + '\n'
        
        // La taille totale doit être divisible par 16
        let padding = if min_size % 16 == 0 { 0 } else { 16 - (min_size % 16) };
        let total_header_size = min_size + padding;
        
        // header_len est la taille totale (dict + padding + '\n')
        let header_len = total_header_size as u16;
        
        // Écrire la taille de l'en-tête (little-endian, 2 bytes)
        writer.write_all(&header_len.to_le_bytes())
            .map_err(|e| format!("Erreur écriture taille header: {}", e))?;
        
        // Écrire l'en-tête Python dict
        writer.write_all(header_str.as_bytes())
            .map_err(|e| format!("Erreur écriture header dict: {}", e))?;
        
        // Ajouter le padding AVANT le newline pour éviter l'indentation
        if padding > 0 {
            let spaces = vec![b' '; padding];
            writer.write_all(&spaces)
                .map_err(|e| format!("Erreur écriture padding: {}", e))?;
        }
        
        // Écrire le newline à la fin
        writer.write_all(b"\n")
            .map_err(|e| format!("Erreur écriture newline: {}", e))?;
        
        Ok(())
    }
    
    /// Sauvegarde les trois vecteurs HDC avec le nombre de tokens dans le nom
    pub fn save_hdc_vectors_with_token_count(
        base_filename: &str,
        content_vector: &[f32],
        position_vector: &[f32],
        pairs_vector: &[f32],
        token_count: usize
    ) -> Result<Vec<String>, String> {
        let mut saved_files = Vec::new();
        
        // Inclure le nombre de tokens dans le nom de fichier (comme le projet de référence)
        let filename_with_count = format!("{}_{}", base_filename, token_count);
        
        // Sauvegarder content.npy
        let content_filename = format!("{}_content.npy", filename_with_count);
        Self::save_vector(&content_filename, content_vector, &[content_vector.len()])?;
        saved_files.push(content_filename);
        
        // Sauvegarder position.npy
        let position_filename = format!("{}_position.npy", filename_with_count);
        Self::save_vector(&position_filename, position_vector, &[position_vector.len()])?;
        saved_files.push(position_filename);
        
        // Sauvegarder pairs.npy
        let pairs_filename = format!("{}_pairs.npy", filename_with_count);
        Self::save_vector(&pairs_filename, pairs_vector, &[pairs_vector.len()])?;
        saved_files.push(pairs_filename);
        
        Ok(saved_files)
    }

    /// Sauvegarde les vecteurs HDC avec les vecteurs de paires individuels pour la reconstruction
    pub fn save_hdc_vectors_with_individual_pairs(
        base_filename: &str,
        content_vector: &[f32],
        position_vector: &[f32],
        pairs_vector: &[f32],
        individual_pairs: &[Vec<f32>],
        token_count: usize
    ) -> Result<Vec<String>, String> {
        let mut saved_files = Vec::new();
        let filename_with_count = format!("{}_{}", base_filename, token_count);
        
        // Sauvegarder content.npy
        let content_filename = format!("{}_content.npy", filename_with_count);
        Self::save_vector(&content_filename, content_vector, &[content_vector.len()])?;
        saved_files.push(content_filename);
        
        // Sauvegarder position.npy
        let position_filename = format!("{}_position.npy", filename_with_count);
        Self::save_vector(&position_filename, position_vector, &[position_vector.len()])?;
        saved_files.push(position_filename);
        
        // Sauvegarder pairs.npy (vecteur bundlé)
        let pairs_filename = format!("{}_pairs.npy", filename_with_count);
        Self::save_vector(&pairs_filename, pairs_vector, &[pairs_vector.len()])?;
        saved_files.push(pairs_filename);
        
        // Sauvegarder les vecteurs de paires individuels pour la reconstruction
        if !individual_pairs.is_empty() {
            // Aplatir tous les vecteurs individuels en un seul tableau
            let mut flat_individual_pairs = Vec::new();
            for pair_vector in individual_pairs {
                flat_individual_pairs.extend_from_slice(pair_vector);
            }
            
            // Sauvegarder avec la forme [nombre_de_tokens, dimensions_par_vecteur]
            let individual_pairs_filename = format!("{}_individual_pairs.npy", filename_with_count);
            let shape = [individual_pairs.len(), individual_pairs[0].len()];
            Self::save_vector(&individual_pairs_filename, &flat_individual_pairs, &shape)?;
            saved_files.push(individual_pairs_filename);
        }
        
        Ok(saved_files)
    }

    /// Sauvegarde les trois vecteurs HDC (méthode legacy sans token count)
    pub fn save_hdc_vectors(
        base_filename: &str,
        content_vector: &[f32],
        position_vector: &[f32],
        pairs_vector: &[f32]
    ) -> Result<Vec<String>, String> {
        // Estimer le nombre de tokens basé sur la longueur des vecteurs
        // Pour l'instant, on utilise une estimation simple
        let estimated_token_count = content_vector.len() / 10000; // Approximation
        
        Self::save_hdc_vectors_with_token_count(
            base_filename,
            content_vector,
            position_vector,
            pairs_vector,
            estimated_token_count.max(1) // Au moins 1 token
        )
    }
    
    /// Valide qu'un fichier .npy peut être lu
    pub fn validate_npy_file(filename: &str) -> Result<bool, String> {
        let path = Path::new(filename);
        if !path.exists() {
            return Ok(false);
        }
        
        let mut file = File::open(path)
            .map_err(|e| format!("Erreur ouverture fichier: {}", e))?;
        
        // Lire le magic string
        let mut magic = [0u8; 6];
        std::io::Read::read_exact(&mut file, &mut magic)
            .map_err(|e| format!("Erreur lecture magic: {}", e))?;
        
        Ok(magic == NPY_MAGIC)
    }
    
    /// Génère un nom de fichier unique basé sur le timestamp
    pub fn generate_filename(prefix: &str) -> String {
        use std::time::{SystemTime, UNIX_EPOCH};
        
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        
        format!("{}_{}", prefix, timestamp)
    }

    /// Lit un fichier .npy et extrait les données vectorielles
    pub fn read_npy_file(file_data: &[u8]) -> Result<Vec<f32>, String> {
        if file_data.len() < 10 {
            return Err("Fichier .npy trop petit".to_string());
        }

        // Vérifier le magic string
        if &file_data[0..6] != NPY_MAGIC {
            return Err("Magic string NumPy invalide".to_string());
        }

        // Vérifier la version
        if &file_data[6..8] != NPY_VERSION {
            return Err("Version NumPy non supportée".to_string());
        }

        // Lire la taille de l'en-tête (little-endian u16)
        let header_len = u16::from_le_bytes([file_data[8], file_data[9]]) as usize;
        
        if file_data.len() < 10 + header_len {
            return Err("Fichier .npy tronqué".to_string());
        }

        // L'en-tête commence à l'offset 10
        let header_end = 10 + header_len;
        
        // Les données commencent après l'en-tête
        let data_start = header_end;
        let data_bytes = &file_data[data_start..];

        // Convertir les bytes en f32 (little-endian)
        if data_bytes.len() % 4 != 0 {
            return Err("Taille des données invalide pour f32".to_string());
        }

        let mut floats = Vec::new();
        for chunk in data_bytes.chunks_exact(4) {
            let bytes = [chunk[0], chunk[1], chunk[2], chunk[3]];
            let float_val = f32::from_le_bytes(bytes);
            floats.push(float_val);
        }

        Ok(floats)
    }

    /// Sauvegarde les vecteurs HDC en mode pur (3 fichiers seulement, comme le projet de référence Python)
    pub fn save_hdc_vectors_pure(
        base_filename: &str,
        content_vector: &[f32],
        position_vector: &[f32],
        pairs_vector: &[f32],
        token_count: usize
    ) -> Result<Vec<String>, String> {
        let mut saved_files = Vec::new();
        let filename_with_count = format!("{}_{}", base_filename, token_count);
        
        // Sauvegarder content.npy
        let content_filename = format!("{}_content.npy", filename_with_count);
        Self::save_vector(&content_filename, content_vector, &[content_vector.len()])?;
        saved_files.push(content_filename);
        
        // Sauvegarder position.npy
        let position_filename = format!("{}_position.npy", filename_with_count);
        Self::save_vector(&position_filename, position_vector, &[position_vector.len()])?;
        saved_files.push(position_filename);
        
        // Sauvegarder pairs.npy (vecteur bundlé seulement)
        let pairs_filename = format!("{}_pairs.npy", filename_with_count);
        Self::save_vector(&pairs_filename, pairs_vector, &[pairs_vector.len()])?;
        saved_files.push(pairs_filename);
        
        Ok(saved_files)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_numpy_header() {
        let shape = vec![10000];
        let dtype = "f4";
        
        let mut buffer = Vec::new();
        let result = NumpyStorage::write_numpy_header(&mut buffer, &shape, dtype);
        
        assert!(result.is_ok());
        assert!(buffer.len() > 0);
        assert_eq!(&buffer[0..6], NPY_MAGIC);
    }
    
    #[test]
    fn test_save_vector() {
        let test_data = vec![1.0, 2.0, 3.0, 4.0];
        let shape = vec![4];
        
        let result = NumpyStorage::save_vector("test_vector.npy", &test_data, &shape);
        assert!(result.is_ok());
        
        // Nettoyer le fichier de test
        let _ = std::fs::remove_file("test_vector.npy");
    }
    
    #[test]
    fn test_save_hdc_vectors() {
        let content = vec![1.0; 10000];
        let position = vec![2.0; 10000];
        let pairs = vec![3.0; 10000];
        
        let result = NumpyStorage::save_hdc_vectors("test_hdc", &content, &position, &pairs);
        assert!(result.is_ok());
        
        let files = result.unwrap();
        assert_eq!(files.len(), 3);
        
        // Nettoyer les fichiers de test
        for file in files {
            let _ = std::fs::remove_file(file);
        }
    }
}




