import {
  useGitHubAppAccessibleRepos,
  useGitHubAppInstallationStatus,
  useGitHubAppUserAuthorizationStatus,
  useStartGitHubAppInstallation,
  useStartGitHubAppUserAuthorization,
} from "@proliferate/cloud-sdk-react";

export interface GitHubRepositoryPickerAccessInput {
  enabled: boolean;
  organizationId: string | null;
  query: string | null;
  cursor: string | null;
  limit: number;
  /**
   * Managed Cloud flows need org + installation. Local clone flows only need a
   * connected GitHub user authorization to browse accessible repos.
   */
  requireOrganization?: boolean;
}

/** Cloud SDK React ownership for GitHub authorization, installation, and catalog access. */
export function useGitHubRepositoryPickerAccess({
  enabled,
  organizationId,
  query,
  cursor,
  limit,
  requireOrganization = true,
}: GitHubRepositoryPickerAccessInput) {
  const userAuthorization = useGitHubAppUserAuthorizationStatus(enabled);
  const startUserAuthorization = useStartGitHubAppUserAuthorization();
  const installation = useGitHubAppInstallationStatus(
    organizationId,
    enabled && organizationId !== null && requireOrganization,
  );
  const startInstallation = useStartGitHubAppInstallation();
  const userAuthorized = userAuthorization.data?.connected === true;
  const installationReady = !requireOrganization || installation.data?.installed === true;
  const prerequisitesReady = userAuthorized && installationReady;
  const catalog = useGitHubAppAccessibleRepos(
    { query, cursor, limit },
    enabled && prerequisitesReady,
  );

  return {
    userAuthorization,
    startUserAuthorization,
    installation,
    startInstallation,
    catalog,
  };
}
