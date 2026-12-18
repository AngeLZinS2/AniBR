const airDateFormatter = new Intl.DateTimeFormat('pt-BR', {
  day: 'numeric',
  month: 'short',
  year: 'numeric',
  timeZone: 'UTC',
});

/** Formats an episode duration in seconds (or already-minute values <= 180) as `NN min`. */
export function formatEpisodeDuration(seconds?: number): string {
  if (typeof seconds !== 'number' || !Number.isFinite(seconds) || seconds <= 0) return '';
  const mins = seconds > 180 ? Math.round(seconds / 60) : Math.round(seconds);
  return mins > 0 ? `${mins} min` : '';
}

/** Formats an ISO date or timestamp into a localized PT-BR short date without timezone drift. */
export function formatEpisodeAirDate(airDate?: string): string {
  const match = /^(\d{4}-\d{2}-\d{2})/.exec(airDate?.trim() ?? '');
  if (!match) return '';
  const day = match[1];
  const date = new Date(`${day}T12:00:00Z`);
  if (Number.isNaN(date.getTime()) || date.toISOString().slice(0, 10) !== day) return '';
  return airDateFormatter.format(date);
}

/** Formats the release year, keeping a trailing hyphen for ongoing series. */
export function formatAnimeYear(year?: number, status?: string): string {
  if (typeof year !== 'number' || !Number.isFinite(year) || year <= 0) return '';
  const normalized = Math.trunc(year);
  return status === 'RELEASING' ? `${normalized}-` : String(normalized);
}

/** Resolves the episode duration label using episode, sibling list, or loaded video duration. */
export function resolveDrawerDuration(
  episodeDuration?: number,
  episodes?: ReadonlyArray<{ duration?: number }>,
  videoDuration?: number,
): string {
  const direct = formatEpisodeDuration(episodeDuration);
  if (direct) return direct;
  if (episodes?.length) {
    for (const item of episodes) {
      const sibling = formatEpisodeDuration(item.duration);
      if (sibling) return sibling;
    }
  }
  return formatEpisodeDuration(videoDuration);
}
