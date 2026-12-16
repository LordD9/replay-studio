import { useQueryClient } from "@tanstack/react-query";
import { useState, type SubmitEvent } from "react";
import { getToken, setToken } from "../api/token";

export function TokenPrompt() {
  const queryClient = useQueryClient();
  const [value, setValue] = useState("");
  const refused = getToken() !== null;

  function submit(event: SubmitEvent<HTMLFormElement>) {
    event.preventDefault();
    const token = value.trim();
    if (token === "") {
      return;
    }
    setToken(token);
    setValue("");
    void queryClient.invalidateQueries();
  }

  return (
    <form className="panel token-prompt" onSubmit={submit}>
      <h2>Access token needed</h2>
      <p className="muted">
        This server asks for a token. It is the value of <code>REPLAY_STUDIO_TOKEN</code> on the
        server. It stays in this browser.
      </p>
      {refused && (
        <p role="alert" className="error">
          The server refused the saved token. Enter it again.
        </p>
      )}
      <label>
        Token
        <input
          type="password"
          autoComplete="off"
          value={value}
          onChange={(event) => {
            setValue(event.target.value);
          }}
        />
      </label>
      <button type="submit">Save token</button>
    </form>
  );
}
