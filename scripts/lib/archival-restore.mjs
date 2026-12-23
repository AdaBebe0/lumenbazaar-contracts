export function createArchivalRestorePlan(entries, { targetContractId, expectedLayoutVersion }) {
  if (!targetContractId || !Number.isInteger(expectedLayoutVersion)) throw new Error("Restore target metadata is required");
  const seen = new Set();
  const plan = entries.map((entry) => {
    if (!entry.key || seen.has(entry.key)) throw new Error(`Duplicate archival key: ${entry.key}`);
    seen.add(entry.key);
    if (entry.storageLayoutVersion !== expectedLayoutVersion) throw new Error("Storage layout mismatch");
    return { key: entry.key, value: entry.value, targetContractId, storageLayoutVersion: expectedLayoutVersion };
  });
  return { targetContractId, expectedLayoutVersion, entries: plan };
}
