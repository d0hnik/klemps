import type { Session } from "@supabase/supabase-js";
import { supabase } from "./supabase";

let initializationPromise: Promise<Session | null> | null = null;

async function restoreOrCreateSession(
  captchaToken?: string,
): Promise<Session | null> {
  const { data, error } = await supabase.auth.getSession();

  if (error) {
    throw error;
  }

  if (data.session) {
    return data.session;
  }

  if (!captchaToken) {
    return null;
  }

  const { data: guest, error: signInError } =
    await supabase.auth.signInAnonymously({
      options: {
        captchaToken,
      },
    });

  if (signInError) {
    throw signInError;
  }

  if (!guest.session) {
    throw new Error("Failed to create anonymous session");
  }

  return guest.session;
}

export function initializeSession(
  captchaToken?: string,
): Promise<Session | null> {
  if (!initializationPromise) {
    initializationPromise = restoreOrCreateSession(captchaToken).finally(() => {
      initializationPromise = null;
    });
  }

  return initializationPromise;
}
