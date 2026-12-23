export function validateReplacementWasm({ activeStorageVersion, replacementStorageVersion, sourceAttestationHash, authorizationRevoked }) {
  if (replacementStorageVersion < activeStorageVersion) throw new Error("Replacement WASM targets an older storage version");
  if (!sourceAttestationHash) throw new Error("Replacement source attestation is required");
  if (authorizationRevoked) throw new Error("Authorization was revoked after simulation");
  return { valid: true, activeStorageVersion, replacementStorageVersion, sourceAttestationHash };
}
