export function formatMemory(bytes: number) {
  if (bytes >= 1024 * 1024 * 1024) {
    return `${(bytes / 1024 / 1024 / 1024).toFixed(1)} GiB`;
  }
  const mb = Math.round(bytes / 1024 / 1024);
  return `${mb} MiB`;
}
