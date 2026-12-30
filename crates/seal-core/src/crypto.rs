use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use base64::Engine;
use ed25519_dalek::pkcs8::EncodePrivateKey;
use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use hkdf::Hkdf;
use rand::rngs::OsRng;
use rcgen::{
    BasicConstraints, Certificate, CertificateParams, DnType, ExtendedKeyUsagePurpose, Ia5String,
    IsCa, KeyPair, KeyUsagePurpose, SanType, PKCS_ED25519,
};
use rustls_pki_types::PrivatePkcs8KeyDer;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use thiserror::Error;
use time::OffsetDateTime;
use uuid::Uuid;
use zeroize::Zeroizing;

#[derive(Debug, Error)]
pub enum CryptoError {
    #[error("invalid SEAL_CA_SEED: expected 32-byte hex (64 chars) or base64")]
    InvalidSeed,
    #[error("hkdf expansion failed")]
    HkdfError,
    #[error("certificate generation failed: {0}")]
    CertError(String),
    #[error("serialization failed: {0}")]
    SerializeError(String),
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum JwtVerifyError {
    #[error("malformed JWT or invalid Ed25519 signature")]
    InvalidToken,
    #[error("JWT has expired")]
    TokenExpired,
    #[error("JWT is bound to machine {token_machine}, not caller {caller_machine}")]
    TokenBoundToParent {
        token_machine: String,
        caller_machine: String,
    },
    #[error("JWT epoch {token_epoch} is revoked (current epoch {current_epoch})")]
    TokenRevoked {
        token_epoch: u64,
        current_epoch: u64,
    },
}

#[derive(Debug, Clone)]
pub struct SvidRequest {
    pub machine_id: String,
    pub from_point: Option<String>,
    pub quarantined: bool,
    pub token_epoch: u64,
    pub caller_ip: String,
    pub ttl_seconds: u64,
    pub now_unix: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MintedSvid {
    pub spiffe_id: String,
    pub machine_id: String,
    pub from_point: Option<String>,
    pub quarantined: bool,
    pub token_epoch: u64,
    pub expires_at_unix: u64,
    pub jti: String,
    pub cert_pem: String,
    pub ca_cert_pem: String,
    pub private_key_pem: String,
    pub jwt: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct IdentityClaims {
    pub iss: String,
    pub sub: String,
    pub mch: String,
    pub from: Option<String>,
    pub quarantined: bool,
    pub ep: u64,
    pub iat: u64,
    pub exp: u64,
    pub jti: String,
    pub caller_ip: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct JwtHeader {
    alg: String,
    typ: String,
    kid: String,
}

pub fn spiffe_id(trust_domain: &str, machine_id: &str, from_point: Option<&str>) -> String {
    match from_point {
        Some(pnt) => format!("spiffe://{trust_domain}/mch/{machine_id}/from/{pnt}"),
        None => format!("spiffe://{trust_domain}/mch/{machine_id}"),
    }
}

pub struct SealAuthority {
    master_seed: Zeroizing<[u8; 32]>,
    trust_domain: String,
    ca_signing_key: SigningKey,
    ca_verifying_key: VerifyingKey,
    ca_kid: String,
    ca_cert: Certificate,
    ca_keypair: KeyPair,
    ca_cert_pem: String,
}

impl SealAuthority {
    pub fn from_seed_str(seed_str: &str, trust_domain: &str) -> Result<Self, CryptoError> {
        let trimmed = seed_str.trim();
        let decoded = if trimmed.len() == 64 && trimmed.chars().all(|c| c.is_ascii_hexdigit()) {
            hex::decode(trimmed).map_err(|_| CryptoError::InvalidSeed)?
        } else {
            STANDARD
                .decode(trimmed)
                .map_err(|_| CryptoError::InvalidSeed)?
        };
        if decoded.len() != 32 {
            return Err(CryptoError::InvalidSeed);
        }
        let mut raw_seed = Zeroizing::new([0u8; 32]);
        raw_seed.copy_from_slice(&decoded);

        let ca_seed = derive_32(&raw_seed, b"virtax-seal:v1:ca", trust_domain.as_bytes())?;
        let ca_signing_key = SigningKey::from_bytes(&ca_seed);
        let ca_verifying_key = ca_signing_key.verifying_key();

        let digest = Sha256::digest(ca_verifying_key.as_bytes());
        let ca_kid = hex::encode(&digest[..8]);

        let ca_keypair = ed25519_to_rcgen_keypair(&ca_signing_key)?;
        let mut ca_params = CertificateParams::default();
        ca_params.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
        ca_params.key_usages = vec![KeyUsagePurpose::KeyCertSign, KeyUsagePurpose::CrlSign];
        ca_params.distinguished_name.push(
            DnType::CommonName,
            format!("virtax-seal Root CA ({trust_domain})"),
        );
        let ca_cert = ca_params
            .self_signed(&ca_keypair)
            .map_err(|e| CryptoError::CertError(e.to_string()))?;
        let ca_cert_pem = ca_cert.pem();

        Ok(Self {
            master_seed: raw_seed,
            trust_domain: trust_domain.to_owned(),
            ca_signing_key,
            ca_verifying_key,
            ca_kid,
            ca_cert,
            ca_keypair,
            ca_cert_pem,
        })
    }

    pub fn trust_domain(&self) -> &str {
        &self.trust_domain
    }

    pub fn ca_kid(&self) -> &str {
        &self.ca_kid
    }

    pub fn ca_cert_pem(&self) -> &str {
        &self.ca_cert_pem
    }

    pub fn ca_public_key_b64(&self) -> String {
        STANDARD.encode(self.ca_verifying_key.as_bytes())
    }

    pub fn mint_svid(&self, req: &SvidRequest) -> Result<MintedSvid, CryptoError> {
        let spiffe = spiffe_id(
            &self.trust_domain,
            &req.machine_id,
            req.from_point.as_deref(),
        );
        let leaf_signing = SigningKey::generate(&mut OsRng);
        let leaf_keypair = ed25519_to_rcgen_keypair(&leaf_signing)?;

        let mut params = CertificateParams::default();
        params.is_ca = IsCa::NoCa;
        params.key_usages = vec![KeyUsagePurpose::DigitalSignature];
        params.extended_key_usages = vec![
            ExtendedKeyUsagePurpose::ClientAuth,
            ExtendedKeyUsagePurpose::ServerAuth,
        ];
        let uri = Ia5String::try_from(spiffe.clone())
            .map_err(|e| CryptoError::CertError(e.to_string()))?;
        params.subject_alt_names = vec![SanType::URI(uri)];
        params
            .distinguished_name
            .push(DnType::CommonName, req.machine_id.clone());

        let expires_at_unix = req.now_unix.saturating_add(req.ttl_seconds);
        let not_before_i64 =
            i64::try_from(req.now_unix).map_err(|e| CryptoError::CertError(e.to_string()))?;
        let not_after_i64 =
            i64::try_from(expires_at_unix).map_err(|e| CryptoError::CertError(e.to_string()))?;
        params.not_before = OffsetDateTime::from_unix_timestamp(not_before_i64)
            .map_err(|e| CryptoError::CertError(e.to_string()))?;
        params.not_after = OffsetDateTime::from_unix_timestamp(not_after_i64)
            .map_err(|e| CryptoError::CertError(e.to_string()))?;

        let leaf_cert = params
            .signed_by(&leaf_keypair, &self.ca_cert, &self.ca_keypair)
            .map_err(|e| CryptoError::CertError(e.to_string()))?;

        let jti = Uuid::new_v4().to_string();
        let claims = IdentityClaims {
            iss: format!("spiffe://{}", self.trust_domain),
            sub: spiffe.clone(),
            mch: req.machine_id.clone(),
            from: req.from_point.clone(),
            quarantined: req.quarantined,
            ep: req.token_epoch,
            iat: req.now_unix,
            exp: expires_at_unix,
            jti: jti.clone(),
            caller_ip: req.caller_ip.clone(),
        };
        let jwt = self.sign_jwt(&claims)?;

        Ok(MintedSvid {
            spiffe_id: spiffe,
            machine_id: req.machine_id.clone(),
            from_point: req.from_point.clone(),
            quarantined: req.quarantined,
            token_epoch: req.token_epoch,
            expires_at_unix,
            jti,
            cert_pem: leaf_cert.pem(),
            ca_cert_pem: self.ca_cert_pem.clone(),
            private_key_pem: leaf_keypair.serialize_pem(),
            jwt,
        })
    }

    pub fn verify_jwt(
        &self,
        token: &str,
        caller_machine_id: &str,
        current_epoch: u64,
        now_unix: u64,
    ) -> Result<IdentityClaims, JwtVerifyError> {
        let mut parts = token.split('.');
        let header_b64 = parts.next().ok_or(JwtVerifyError::InvalidToken)?;
        let payload_b64 = parts.next().ok_or(JwtVerifyError::InvalidToken)?;
        let sig_b64 = parts.next().ok_or(JwtVerifyError::InvalidToken)?;
        if parts.next().is_some() {
            return Err(JwtVerifyError::InvalidToken);
        }

        let header_bytes = URL_SAFE_NO_PAD
            .decode(header_b64)
            .map_err(|_| JwtVerifyError::InvalidToken)?;
        let header: JwtHeader =
            serde_json::from_slice(&header_bytes).map_err(|_| JwtVerifyError::InvalidToken)?;
        if header.alg != "EdDSA" || header.typ != "JWT" {
            return Err(JwtVerifyError::InvalidToken);
        }

        let sig_bytes = URL_SAFE_NO_PAD
            .decode(sig_b64)
            .map_err(|_| JwtVerifyError::InvalidToken)?;
        let sig_arr: [u8; 64] = sig_bytes
            .try_into()
            .map_err(|_| JwtVerifyError::InvalidToken)?;
        let signature = Signature::from_bytes(&sig_arr);

        let signing_input = format!("{header_b64}.{payload_b64}");
        self.ca_verifying_key
            .verify(signing_input.as_bytes(), &signature)
            .map_err(|_| JwtVerifyError::InvalidToken)?;

        let payload_bytes = URL_SAFE_NO_PAD
            .decode(payload_b64)
            .map_err(|_| JwtVerifyError::InvalidToken)?;
        let claims: IdentityClaims =
            serde_json::from_slice(&payload_bytes).map_err(|_| JwtVerifyError::InvalidToken)?;

        if now_unix >= claims.exp {
            return Err(JwtVerifyError::TokenExpired);
        }
        if claims.mch != caller_machine_id {
            return Err(JwtVerifyError::TokenBoundToParent {
                token_machine: claims.mch,
                caller_machine: caller_machine_id.to_owned(),
            });
        }
        if claims.ep < current_epoch {
            return Err(JwtVerifyError::TokenRevoked {
                token_epoch: claims.ep,
                current_epoch,
            });
        }
        Ok(claims)
    }

    pub fn derive_enclave_public_key_b64(
        &self,
        owner_machine_id: &str,
        key_name: &str,
    ) -> Result<String, CryptoError> {
        let sk = self.derive_enclave_signing_key(owner_machine_id, key_name)?;
        Ok(STANDARD.encode(sk.verifying_key().as_bytes()))
    }

    pub fn sign_enclave(
        &self,
        owner_machine_id: &str,
        key_name: &str,
        payload: &[u8],
    ) -> Result<(String, String), CryptoError> {
        let sk = self.derive_enclave_signing_key(owner_machine_id, key_name)?;
        let sig = sk.sign(payload);
        let pub_b64 = STANDARD.encode(sk.verifying_key().as_bytes());
        let sig_b64 = STANDARD.encode(sig.to_bytes());
        Ok((pub_b64, sig_b64))
    }

    fn derive_enclave_signing_key(
        &self,
        owner_machine_id: &str,
        key_name: &str,
    ) -> Result<SigningKey, CryptoError> {
        let info = format!("{owner_machine_id}\0{key_name}");
        let seed = derive_32(&self.master_seed, b"virtax-seal:v1:enclave", info.as_bytes())?;
        Ok(SigningKey::from_bytes(&seed))
    }

    fn sign_jwt(&self, claims: &IdentityClaims) -> Result<String, CryptoError> {
        let header = JwtHeader {
            alg: "EdDSA".to_owned(),
            typ: "JWT".to_owned(),
            kid: self.ca_kid.clone(),
        };
        let header_b64 = URL_SAFE_NO_PAD.encode(
            serde_json::to_vec(&header).map_err(|e| CryptoError::SerializeError(e.to_string()))?,
        );
        let payload_b64 = URL_SAFE_NO_PAD.encode(
            serde_json::to_vec(claims).map_err(|e| CryptoError::SerializeError(e.to_string()))?,
        );
        let signing_input = format!("{header_b64}.{payload_b64}");
        let sig = self.ca_signing_key.sign(signing_input.as_bytes());
        let sig_b64 = URL_SAFE_NO_PAD.encode(sig.to_bytes());
        Ok(format!("{signing_input}.{sig_b64}"))
    }
}

fn derive_32(
    ikm: &[u8; 32],
    salt: &[u8],
    info: &[u8],
) -> Result<Zeroizing<[u8; 32]>, CryptoError> {
    let hk = Hkdf::<Sha256>::new(Some(salt), ikm);
    let mut okm = Zeroizing::new([0u8; 32]);
    hk.expand(info, &mut *okm)
        .map_err(|_| CryptoError::HkdfError)?;
    Ok(okm)
}

fn ed25519_to_rcgen_keypair(signing_key: &SigningKey) -> Result<KeyPair, CryptoError> {
    let pkcs8 = signing_key
        .to_pkcs8_der()
        .map_err(|e| CryptoError::CertError(e.to_string()))?;
    let der = PrivatePkcs8KeyDer::from(pkcs8.as_bytes().to_vec());
    KeyPair::from_pkcs8_der_and_sign_algo(&der, &PKCS_ED25519)
        .map_err(|e| CryptoError::CertError(e.to_string()))
}
