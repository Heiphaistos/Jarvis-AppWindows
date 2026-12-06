//! Couche post-quantique de la mise à jour (modèle commun, copié dans chaque appli Tauri).
//!
//! Le plugin Tauri vérifie l'installeur avec minisign (Ed25519). On ajoute une SECONDE signature, ML-DSA-65 (FIPS 204) :
//! `latest.json` porte un champ `pq_signature` = signature ML-DSA du message canonique ci-dessous (version, et pour chaque
//! plateforme : url + signature minisign de l'installeur). Une mise à jour n'est acceptée que si les DEUX tiennent : un
//! ordinateur quantique qui casserait Ed25519 ne peut pas forger de mise à jour (il changerait la signature minisign du
//! manifeste, donc invaliderait la signature ML-DSA). Signature faite en CI (scripts/sign-update-pq.mjs).
use base64::Engine;
use fips204::ml_dsa_65;
use fips204::traits::{SerDes, Verifier};
use serde_json::Value;

/// Clé publique ML-DSA-65 de cette appli (base64). La clé privée est le secret CI `UPDATE_SIGNING_KEY_PQ`.
const PUBLIC_KEY_B64: &str = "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";
/// Séparation de domaine : une signature d'une autre appli ou d'un autre usage ne passe pas.
const DOMAIN: &str = "forge update pq1|jarvis\n";

/// Message canonique signé : identique à scripts/sign-update-pq.mjs.
pub fn canonical_message(manifest: &Value) -> Option<String> {
    let version = manifest.get("version")?.as_str()?;
    let mut lines: Vec<String> = Vec::new();
    for (platform, entry) in manifest.get("platforms")?.as_object()? {
        lines.push(format!("{platform}|{}|{}", entry.get("url")?.as_str()?, entry.get("signature")?.as_str()?));
    }
    if lines.is_empty() {
        return None;
    }
    lines.sort();
    Some(format!("{DOMAIN}version:{version}\n{}\n", lines.join("\n")))
}

fn verify_with(public_key_b64: &str, message: &[u8], signature_b64: &str) -> Result<(), String> {
    let b64 = base64::engine::general_purpose::STANDARD;
    let pk_bytes: [u8; ml_dsa_65::PK_LEN] = b64
        .decode(public_key_b64.trim())
        .map_err(|_| "clé publique post-quantique illisible".to_string())?
        .try_into()
        .map_err(|_| "clé publique post-quantique de mauvaise taille".to_string())?;
    let sig: [u8; ml_dsa_65::SIG_LEN] = b64
        .decode(signature_b64.trim())
        .map_err(|_| "signature post-quantique illisible".to_string())?
        .try_into()
        .map_err(|_| "signature post-quantique de mauvaise taille".to_string())?;
    let pk = ml_dsa_65::PublicKey::try_from_bytes(pk_bytes).map_err(|_| "clé publique post-quantique invalide".to_string())?;
    if pk.verify(message, &sig, &[]) { Ok(()) } else { Err("signature post-quantique invalide".to_string()) }
}

/// Vérifie le manifeste de mise à jour (tel que le plugin l'a reçu : `update.rawJson`) avec la clé embarquée.
pub fn verify_manifest(manifest: &Value) -> Result<(), String> {
    verify_manifest_with(PUBLIC_KEY_B64, manifest)
}

fn verify_manifest_with(public_key_b64: &str, manifest: &Value) -> Result<(), String> {
    let sig = manifest.get("pq_signature").and_then(Value::as_str).ok_or("signature post-quantique absente : mise à jour refusée")?;
    let message = canonical_message(manifest).ok_or("manifeste de mise à jour incomplet")?;
    verify_with(public_key_b64, message.as_bytes(), sig)
}

/// Vérifie un fichier isolé (ex. exe portable) : la signature couvre `DOMAIN + nom + SHA-256` (hex minuscule).
pub fn verify_file(name: &str, sha256_hex: &str, signature_b64: &str) -> Result<(), String> {
    let message = format!("{DOMAIN}file:{name}\nsha256:{}\n", sha256_hex.to_ascii_lowercase());
    verify_with(PUBLIC_KEY_B64, message.as_bytes(), signature_b64)
}

/// Commande Tauri : à appeler depuis le front AVANT de proposer ou de télécharger la mise à jour.
#[tauri::command]
pub fn update_verify_pq(raw: Value) -> Result<(), String> {
    verify_manifest(&raw)
}

#[cfg(test)]
mod tests {
    use super::*;
    use fips204::traits::Signer;
    use serde_json::json;

    fn signed(manifest: &mut Value) -> String {
        let (pk, sk) = ml_dsa_65::try_keygen().unwrap();
        let msg = canonical_message(manifest).unwrap();
        let sig = sk.try_sign(msg.as_bytes(), &[]).unwrap();
        let b64 = base64::engine::general_purpose::STANDARD;
        manifest["pq_signature"] = json!(b64.encode(sig));
        b64.encode(pk.into_bytes())
    }

    fn sample() -> Value {
        json!({ "version": "1.2.3", "notes": "x", "platforms": {
            "windows-x86_64": { "url": "https://example.test/a.exe", "signature": "SIGA" },
            "linux-x86_64": { "url": "https://example.test/a.AppImage", "signature": "SIGB" } } })
    }

    #[test]
    fn accepts_a_signed_manifest_and_ignores_extra_fields() {
        let mut m = sample();
        let pk = signed(&mut m);
        m["notes"] = json!("changed notes are not covered");
        assert!(verify_manifest_with(&pk, &m).is_ok());
    }

    #[test]
    fn refuses_tampering() {
        let mut m = sample();
        let pk = signed(&mut m);
        for edit in [
            |v: &mut Value| v["version"] = json!("9.9.9"),
            |v: &mut Value| v["platforms"]["windows-x86_64"]["url"] = json!("https://evil.test/a.exe"),
            |v: &mut Value| v["platforms"]["windows-x86_64"]["signature"] = json!("EVIL"),
            |v: &mut Value| { v["platforms"]["mac"] = json!({"url": "u", "signature": "s"}); },
        ] {
            let mut t = m.clone();
            edit(&mut t);
            assert!(verify_manifest_with(&pk, &t).is_err());
        }
    }

    #[test]
    fn refuses_missing_wrong_or_garbage_signature() {
        let mut m = sample();
        let pk = signed(&mut m);
        let mut none = m.clone();
        none.as_object_mut().unwrap().remove("pq_signature");
        assert!(verify_manifest_with(&pk, &none).is_err());
        let mut junk = m.clone();
        junk["pq_signature"] = json!("not base64 !!");
        assert!(verify_manifest_with(&pk, &junk).is_err());
        let mut other = sample();
        let other_pk = signed(&mut other);
        assert!(verify_manifest_with(&other_pk, &m).is_err(), "signature d'une autre clé");
    }

    #[test]
    fn shipped_key_rejects_a_test_signature() {
        let mut m = sample();
        signed(&mut m);
        assert!(verify_manifest(&m).is_err());
    }
}
