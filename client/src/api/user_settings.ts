import { api } from "./client";
import type {
  UpdateUserSettingsRequest,
  UserSettingsDTO,
} from "./generated/types";

export const userSettingsApi = api.injectEndpoints({
  endpoints: (builder) => ({
    getUserSettings: builder.query<UserSettingsDTO, void>({
      query: () => ({
        url: "/user_settings/me",
        method: "GET",
      }),
      providesTags: ["UserSettings"],
    }),
    updateUserSettings: builder.mutation<
      UserSettingsDTO,
      UpdateUserSettingsRequest
    >({
      query: (body) => ({
        url: "/user_settings/me",
        method: "PATCH",
        body,
      }),
      invalidatesTags: ["UserSettings"],
    }),
  }),
});

export const { useGetUserSettingsQuery, useUpdateUserSettingsMutation } =
  userSettingsApi;
