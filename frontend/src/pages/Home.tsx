import { Button, CircularProgress, Paper, Typography } from "@mui/material";
import { useEffect, useState } from "react";

import CentredPage from "@/components/CentredPage";
import { fetchAuthEnabled, fetchMessage, logout } from "@/lib/api";

export default function Home() {
  const [message, setMessage] = useState<string | null>(null);
  const [authEnabled, setAuthEnabled] = useState(false);

  useEffect(() => {
    fetchMessage()
      .then((data) => setMessage(data.message))
      .catch(() => setMessage("Couldn't reach the server!"));
    fetchAuthEnabled()
      .then(setAuthEnabled)
      .catch(() => setAuthEnabled(false));
  }, []);

  async function handleLogout() {
    await logout();
    // Reloading sends the request through nginx again, which redirects to the login page.
    window.location.replace("/");
  }

  return (
    <CentredPage>
      {message === null ? (
        <CircularProgress />
      ) : (
        <Paper
          elevation={3}
          sx={{ display: "flex", flexDirection: "column", gap: 2, p: 3 }}
        >
          <Typography
            variant="h5"
            sx={{ fontWeight: 600, textAlign: "center" }}
          >
            Rust Base Server
          </Typography>
          <Typography>{message}</Typography>
          {authEnabled && (
            <Button variant="contained" onClick={handleLogout}>
              Log out
            </Button>
          )}
        </Paper>
      )}
    </CentredPage>
  );
}
