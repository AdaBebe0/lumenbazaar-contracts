export function classifySorobanHostError(error) {
  const text = typeof error === "string" ? error : error?.message ?? JSON.stringify(error);
  const match = text.match(/Error\(([^,]+),\s*#(\d+)\)/i);
  return {
    category: /auth|signature|unauthorized/i.test(text) ? "authorization" :
      /budget|resource|cpu|memory/i.test(text) ? "resource" :
      /contract/i.test(text) ? "contract" : "host",
    code: match ? Number(match[2]) : undefined,
    domain: match?.[1],
    message: text,
  };
}

export function decodeHostError(error) {
  const diagnostic = classifySorobanHostError(error);
  return { ...diagnostic, retryable: diagnostic.category === "resource" };
}
