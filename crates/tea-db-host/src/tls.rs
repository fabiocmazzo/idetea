//! O TLS do PostgreSQL e o que ele tem em comum com o do MySQL.

use std::path::Path;
use std::sync::Arc;

use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::crypto::{CryptoProvider, ring, verify_tls12_signature, verify_tls13_signature};
use rustls::pki_types::pem::PemObject;
use rustls::pki_types::{CertificateDer, ServerName, UnixTime};
use rustls::{ClientConfig, DigitallySignedStruct, RootCertStore, SignatureScheme};
use serde::Deserialize;

use crate::{Connect, Failure, codes};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Mode {
    /// Cifra e confere que o servidor é quem diz ser.
    #[default]
    Verify,
    /// Cifra, mas aceita qualquer certificado.
    Unverified,
    Off,
}

/// O `ring`, e não o `aws-lc-rs`, que pede CMake (e NASM no Windows) para compilar. O aviso de obsoleto é por ele não ter
/// troca de chaves pós-quântica.
#[allow(deprecated)]
pub(crate) fn provider() -> CryptoProvider {
    ring::default_provider()
}

fn extra(path: &Path) -> Result<Vec<CertificateDer<'static>>, Failure> {
    let certs = CertificateDer::pem_file_iter(path).and_then(Iterator::collect::<Result<Vec<_>, _>>);
    certs.ok().filter(|c| !c.is_empty()).ok_or(Failure::code(codes::BAD_CA))
}

/// Confere o arquivo antes de conectar, para o erro falar dele e não da conexão.
pub(crate) fn check_ca(c: &Connect) -> Result<(), Failure> {
    match (&c.ca, c.tls) {
        (Some(path), Mode::Verify) => extra(path).map(drop),
        _ => Ok(()),
    }
}

pub(crate) fn client(c: &Connect) -> Result<ClientConfig, Failure> {
    let provider = Arc::new(provider());
    let builder = ClientConfig::builder_with_provider(provider.clone())
        .with_safe_default_protocol_versions()
        .map_err(|e| Failure::raw(e.to_string()))?;
    if c.tls == Mode::Unverified {
        let verifier = Arc::new(AnyCertificate(provider));
        return Ok(builder.dangerous().with_custom_certificate_verifier(verifier).with_no_client_auth());
    }
    let mut roots = RootCertStore::empty();
    roots.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
    if let Some(path) = &c.ca {
        for cert in extra(path)? {
            roots.add(cert).map_err(|_| Failure::code(codes::BAD_CA))?;
        }
    }
    Ok(builder.with_root_certificates(roots).with_no_client_auth())
}

/// Aceita qualquer certificado, mas ainda confere que o servidor tem a chave dele.
#[derive(Debug)]
struct AnyCertificate(Arc<CryptoProvider>);

impl ServerCertVerifier for AnyCertificate {
    fn verify_server_cert(
        &self,
        _end_entity: &CertificateDer<'_>,
        _intermediates: &[CertificateDer<'_>],
        _server_name: &ServerName<'_>,
        _ocsp_response: &[u8],
        _now: UnixTime,
    ) -> Result<ServerCertVerified, rustls::Error> {
        Ok(ServerCertVerified::assertion())
    }

    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        verify_tls12_signature(message, cert, dss, &self.0.signature_verification_algorithms)
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        verify_tls13_signature(message, cert, dss, &self.0.signature_verification_algorithms)
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.0.signature_verification_algorithms.supported_schemes()
    }
}
