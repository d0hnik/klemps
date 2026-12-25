import { createApi, fetchBaseQuery } from "@reduxjs/toolkit/query/react";
import { supabase } from "../auth/supabase";

export const api = createApi({
    reducerPath: "api",

    baseQuery: fetchBaseQuery({
        baseUrl: import.meta.env.VITE_API_URL,

        prepareHeaders: async (headers) => {
            const { data } = await supabase.auth.getSession();

            if (data.session) {
                headers.set(
                    "Authorization",
                    `Bearer ${data.session.access_token}`,
                );
            }

            return headers;
        },
    }),

    tagTypes: ["CurrentUser"],

    endpoints: () => ({}),
});