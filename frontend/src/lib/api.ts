export async function fetchMessage(): Promise<{ message: string }> {
  const res = await fetch("/api/message");
  if (!res.ok) throw new Error(`request failed: ${res.status}`);
  return res.json();
}

/** Whether the site is behind rocket-auth-server, so a log out button works. */
export async function fetchAuthEnabled(): Promise<boolean> {
  const res = await fetch("/api/auth_enabled");
  if (!res.ok) return false;
  const data: { auth_enabled: boolean } = await res.json();
  return data.auth_enabled;
}

/** Logs out of rocket-auth-server. nginx answers `/api/logout` on every protected site. */
export async function logout(): Promise<void> {
  await fetch("/api/logout", {
    method: "POST",
    credentials: "include",
  });
}
