// Modules HDC
pub mod hdc {
    pub mod dictionary;
    pub mod encoder;
}

// Modules de traitement de fichiers
pub mod file_processing {
    pub mod converter;
}

// Module de stockage
pub mod storage {
    pub mod numpy;
}

use serde::{Deserialize, Serialize};
use crate::file_processing::converter::FileConverter;
use crate::hdc::encoder::HDCEncoder;
use crate::storage::numpy::NumpyStorage;
use tauri::{Manager, Emitter};

/// Résultat complet du traitement d'un fichier
#[derive(Serialize, Deserialize)]
pub struct ProcessingResult {
    pub hex_data: String,
    pub file_name: String,
    pub file_size: usize,
    pub hdc_vectors: HDCVectors,
    pub stats: ProcessingStats,
    pub saved_files: Vec<String>,
}

/// Vecteurs HDC générés
#[derive(Serialize, Deserialize)]
pub struct HDCVectors {
    pub content: Vec<f32>,
    pub position: Vec<f32>,
    pub pairs: Vec<f32>,
}

/// Statistiques de traitement
#[derive(Serialize, Deserialize)]
pub struct ProcessingStats {
    pub original_bytes: usize,
    pub hex_tokens: usize,
    pub unique_tokens: usize,
    pub processing_time_ms: u64,
    pub storage_size_mb: f64,
}

/// Sous-module regroupant toutes les commandes Tauri pour éviter les collisions de macros
pub mod commands {
    use super::*;

    /// Commande Tauri pour traiter un fichier
    #[tauri::command]
    pub async fn process_file(file_name: String, file_data: Vec<u8>) -> Result<ProcessingResult, String> {
        let start_time = std::time::Instant::now();

        // Étape 1: Conversion du fichier en hexadécimal
        let conversion_result = FileConverter::process_file(&file_data, &file_name);

        // Étape 2: Encodage HDC
        let encoder = HDCEncoder::new(42); // Seed fixe pour la reproductibilité
        let hdc_encoding = encoder
            .encode(&conversion_result.hex_data)
            .map_err(|e| format!("Erreur d'encodage HDC: {}", e))?;

        // Étape 3: Génération des fichiers .npy en mode HDC pur (3 fichiers seulement)
        let base_filename = NumpyStorage::generate_filename(&conversion_result.file_name.replace('.', "_"));
        let token_count = hdc_encoding.hex_tokens.len();
        let saved_files = NumpyStorage::save_hdc_vectors_pure(
            &base_filename,
            &hdc_encoding.content_vector,
            &hdc_encoding.position_vector,
            &hdc_encoding.pairs_vector,
            token_count,
        )?;

        // Étape 4: Calcul des statistiques
        let processing_time = start_time.elapsed();
        let total_storage_size =
            (hdc_encoding.content_vector.len() + hdc_encoding.position_vector.len() + hdc_encoding.pairs_vector.len())
                * 4; // 4 bytes par f32

        let stats = ProcessingStats {
            original_bytes: conversion_result.file_size,
            hex_tokens: conversion_result.hex_data.len() / 2,
            unique_tokens: FileConverter::generate_stats(&conversion_result.hex_data).unique_tokens,
            processing_time_ms: processing_time.as_millis() as u64,
            storage_size_mb: total_storage_size as f64 / (1024.0 * 1024.0),
        };

        // Étape 5: Préparation du résultat
        let hdc_vectors = HDCVectors {
            content: hdc_encoding.content_vector,
            position: hdc_encoding.position_vector,
            pairs: hdc_encoding.pairs_vector,
        };

        let result = ProcessingResult {
            hex_data: conversion_result.hex_data,
            file_name: conversion_result.file_name,
            file_size: conversion_result.file_size,
            hdc_vectors,
            stats,
            saved_files,
        };

        Ok(result)
    }

    /// Commande Tauri pour tester la conversion hex
    #[tauri::command]
    pub fn test_hex_conversion(input: String) -> Result<String, String> {
        let bytes = input.as_bytes();
        let hex = FileConverter::bytes_to_hex(bytes);
        Ok(hex)
    }

    /// Commande Tauri pour valider une chaîne hexadécimale
    #[tauri::command]
    pub fn validate_hex(hex: String) -> bool {
        FileConverter::validate_hex(&hex)
    }

    /// Commande Tauri pour obtenir des statistiques sur une chaîne hex
    #[tauri::command]
    pub fn get_hex_stats(hex: String) -> Result<serde_json::Value, String> {
        let stats = FileConverter::generate_stats(&hex);
        serde_json::to_value(stats).map_err(|e| format!("Erreur de sérialisation: {}", e))
    }

    /// Commande Tauri pour valider un fichier .npy
    #[tauri::command]
    pub fn validate_npy_file(filename: String) -> Result<bool, String> {
        NumpyStorage::validate_npy_file(&filename)
    }

    /// Commande Tauri pour décoder des vecteurs HDC en hex
    #[tauri::command]
    pub fn decode_hdc_vectors(individual_pairs: Vec<Vec<f32>>, original_tokens_count: usize) -> Result<Vec<String>, String> {
        let encoder = HDCEncoder::new(42); // Même seed que pour l'encodage
        
        // Convertir Vec<Vec<f32>> en Vec<Array1<f32>>
        let pairs_arrays: Vec<ndarray::Array1<f32>> = individual_pairs
            .into_iter()
            .map(|v| ndarray::Array1::from_vec(v))
            .collect();
        
        encoder.decode_from_individual_pairs(&pairs_arrays, original_tokens_count)
    }

    /// Commande Tauri pour décoder à partir d'un fichier .npy de paires (méthode legacy avec individual pairs)
    #[tauri::command]
    pub fn decode_hdc_from_npy(npy_file_data: Vec<u8>, original_tokens_count: usize) -> Result<Vec<String>, String> {
        // Lire le fichier .npy et extraire les données
        let flat_data = NumpyStorage::read_npy_file(&npy_file_data)?;
        
        // Les données sont stockées comme un vecteur plat, nous devons les restructurer
        // Chaque vecteur de paire fait 10000 dimensions
        const VECTOR_SIZE: usize = 10000;
        
        if flat_data.len() % VECTOR_SIZE != 0 {
            return Err(format!("Taille des données invalide: {} éléments, attendu multiple de {}", 
                             flat_data.len(), VECTOR_SIZE));
        }
        
        let num_vectors = flat_data.len() / VECTOR_SIZE;
        
        // Vérifier que le nombre de vecteurs correspond au nombre de tokens attendu
        if num_vectors != original_tokens_count {
            return Err(format!("Nombre de vecteurs ({}) ne correspond pas au nombre de tokens attendu ({})", 
                             num_vectors, original_tokens_count));
        }
        
        // Restructurer en vecteurs individuels
        let mut individual_pairs = Vec::new();
        for i in 0..num_vectors {
            let start = i * VECTOR_SIZE;
            let end = start + VECTOR_SIZE;
            let vector_data = flat_data[start..end].to_vec();
            individual_pairs.push(ndarray::Array1::from_vec(vector_data));
        }
        
        // Utiliser la fonction de décodage existante
        let encoder = HDCEncoder::new(42); // Même seed que pour l'encodage
        encoder.decode_from_individual_pairs(&individual_pairs, original_tokens_count)
    }

    /// Commande Tauri pour reconstruction HDC pure (3 fichiers : content, position, pairs bundlé)
    #[tauri::command]
    pub fn decode_pure_hdc_from_files(
        content_data: Vec<u8>,
        position_data: Vec<u8>,
        pairs_data: Vec<u8>,
        original_tokens_count: usize
    ) -> Result<Vec<String>, String> {
        // Lire les 3 fichiers .npy
        let content_vector = NumpyStorage::read_npy_file(&content_data)?;
        let position_vector = NumpyStorage::read_npy_file(&position_data)?;
        let pairs_vector = NumpyStorage::read_npy_file(&pairs_data)?;
        
        // Utiliser la reconstruction HDC pure
        let encoder = HDCEncoder::new(42); // Même seed que pour l'encodage
        encoder.decode_pure_hdc(&content_vector, &position_vector, &pairs_vector, original_tokens_count)
    }

    // Commande de test originale
    #[tauri::command]
    pub fn greet(name: &str) -> String {
        format!("Hello, {}! You've been greeted from Rust!", name)
    }

    /// Commande pour ouvrir un fichier via le menu
    #[tauri::command]
    pub async fn open_file_dialog() -> Result<String, String> {
        Ok("File dialog opened".to_string())
    }

    /// Commande pour sauvegarder un fichier
    #[tauri::command]
    pub async fn save_file() -> Result<String, String> {
        Ok("File saved".to_string())
    }

    /// Commande pour créer un nouveau fichier
    #[tauri::command]
    pub async fn new_file() -> Result<String, String> {
        Ok("New file created".to_string())
    }

    /// Commande pour quitter l'application
    #[tauri::command]
    pub async fn quit_app(app_handle: tauri::AppHandle) -> Result<(), String> {
        app_handle.exit(0);
        Ok(())
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            commands::greet,
            commands::process_file,
            commands::validate_hex,
            commands::get_hex_stats,
            commands::validate_npy_file,
            commands::decode_hdc_vectors,
            commands::decode_hdc_from_npy,
            commands::decode_pure_hdc_from_files,
            commands::open_file_dialog,
            commands::save_file,
            commands::new_file,
            commands::quit_app
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
