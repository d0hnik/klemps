import { useEffect, useRef, useState, type PropsWithChildren } from "react";
import { useDispatch } from "react-redux";
import type { Session } from "@supabase/supabase-js";

import { AuthContext } from "../../auth/AuthContext";
import { initializeSession } from "../../auth/session";
import { supabase } from "../../auth/supabase";
import { useGetCurrentUserQuery } from "../../api/user";
import { api } from "../../api/client";
import { Turnstile } from "@marsidev/react-turnstile";

export function AuthProvider({ children }: PropsWithChildren) {
  const dispatch = useDispatch();

  const [session, setSession] = useState<Session | null>(null);
  const [isInitializing, setIsInitializing] = useState(true);
  const [authError, setAuthError] = useState<string | null>(null);
  const [attempt, setAttempt] = useState(0);

  const [requiresCaptcha, setRequiresCaptcha] = useState(false);
  const [captchaToken, setCaptchaToken] = useState<string | undefined>();

  const previousUserId = useRef<string | null>(null);

  useEffect(() => {
    let cancelled = false;

    async function initialize() {
      setIsInitializing(true);
      setAuthError(null);
      setRequiresCaptcha(false);

      try {
        const session = await initializeSession(captchaToken);

        if (!cancelled) {
          if (session) {
            setSession(session);
          } else {
            setRequiresCaptcha(true);
          }
        }
      } catch (error) {
        if (!cancelled) {
          setAuthError(
            error instanceof Error ? error.message : "Authentication failed",
          );
        }
      } finally {
        if (!cancelled) {
          setIsInitializing(false);
        }
      }
    }

    void initialize();

    return () => {
      cancelled = true;
    };
  }, [attempt, captchaToken]);

  useEffect(() => {
    const { data } = supabase.auth.onAuthStateChange((event, session) => {
      const userId = session?.user.id ?? null;

      if (
        previousUserId.current !== null &&
        previousUserId.current !== userId
      ) {
        dispatch(api.util.resetApiState());
      }

      previousUserId.current = userId;
      setSession(session);

      if (event === "SIGNED_OUT") {
        setAuthError("Your session has ended");
      } else if (session) {
        setAuthError(null);
      }
    });

    return () => {
      data.subscription.unsubscribe();
    };
  }, [dispatch]);

  const {
    data: user,
    isLoading,
    isError,
    refetch,
  } = useGetCurrentUserQuery(undefined, {
    skip: !session || isInitializing,
  });

  function retry() {
    if (authError || !session) {
      setCaptchaToken(undefined);
      setAttempt((previous) => previous + 1);
    } else {
      void refetch();
    }
  }

  if (requiresCaptcha && !session && !authError) {
    return (
      <Turnstile
        siteKey={import.meta.env.VITE_TURNSTILE_SITE_KEY}
        onSuccess={(token) => {
          setRequiresCaptcha(false);
          setCaptchaToken(token);
          setIsInitializing(true);
        }}
        onError={() => {
          setRequiresCaptcha(false);
          setAuthError("CAPTCHA verification failed");
        }}
        onExpire={() => {
          setRequiresCaptcha(false);
          setAuthError("CAPTCHA verification expired");
        }}
      />
    );
  }

  return (
    <AuthContext.Provider
      value={{
        user: session ? (user ?? null) : null,
        isLoading: isInitializing || isLoading,
        error: authError ?? (isError ? "Failed to load profile" : null),
        retry,
      }}
    >
      {children}
    </AuthContext.Provider>
  );
}
