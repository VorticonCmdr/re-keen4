/* Keen 4 audio chunk layout (AUDIOCK4.H).
 * STARTPCSOUNDS/STARTADLIBSOUNDS confirmed from image SD_SetSoundMode.
 * TODO(stage5): NUMSNDCHUNKS / STARTDIGISOUNDS / STARTMUSIC / NUMSOUNDS are
 * PLACEHOLDERS until derived from the image. */
#define NUMSOUNDS	52	/* 0x34 - from CA_LoadAllSounds loop bound */
#define NUMSNDCHUNKS	162	/* 0xa2 - from CA_SetAllPurge audio purge loop */
#define STARTPCSOUNDS	0
#define STARTADLIBSOUNDS	0x34
#define STARTDIGISOUNDS	0x68
#define STARTMUSIC		0x9c
