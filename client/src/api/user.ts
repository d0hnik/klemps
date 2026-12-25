import { api } from "./client";
import type { UpdateProfileRequest, UserDTO } from "./generated/types";

export const userApi = api.injectEndpoints({
    endpoints: (builder) => ({
        getCurrentUser: builder.query<UserDTO, void>({
            query: () => ({
                url: "/users/me",
                method: "GET",
            }),
            providesTags: ["CurrentUser"],
        }),

        updateProfile: builder.mutation<UserDTO, UpdateProfileRequest>({
            query: (body) => ({
                url: "/users/me",
                method: "PATCH",
                body,
            }),
            invalidatesTags: ["CurrentUser"],
        }),
    }),
});

export const {
    useGetCurrentUserQuery,
    useUpdateProfileMutation,
} = userApi;