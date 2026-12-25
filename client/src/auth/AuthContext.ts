import { createContext } from "react";
import type { UserDTO } from "../api/generated/types";

export interface AuthContextValue {
    user: UserDTO | null;
    isLoading: boolean;
    error: string | null;
    retry: () => void;
}

export const AuthContext = createContext<AuthContextValue | null>(null);