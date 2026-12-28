#include "sam.h"
#include <stdio.h>
#include <stdlib.h>

extern void *hts_open ( const char *fn, const char *mode );
extern int hts_close ( void *fp );
extern void *sam_hdr_read ( void *fp );
extern void sam_hdr_destroy ( void *header );
#undef bam_init1
#undef bam_destroy1
extern void *bam_init1 ( void );
extern void bam_destroy1 ( void *b );
extern int modern_sam_read1 ( void *fp, void *header, void *b ) __asm__ ( "_sam_read1" );

typedef struct
{
  size_t l, m;
  char *s;
} modern_kstring_t;

extern int sam_format1 ( const void *header, const void *b, modern_kstring_t *str );

samfile_t *samopen ( const char *fn, const char *mode, const void *aux )
{
  samfile_t *fp;
  ( void ) aux;

  fp = ( samfile_t * ) calloc ( 1, sizeof ( samfile_t ) );

  if ( fp == NULL )
    {
      return NULL;
    }

  fp->handle = hts_open ( fn, "r" );

  if ( fp->handle == NULL )
    {
      free ( fp );
      return NULL;
    }

  fp->modern_header = sam_hdr_read ( fp->handle );
  fp->modern_record = bam_init1();

  if ( fp->modern_header == NULL || fp->modern_record == NULL )
    {
      samclose ( fp );
      return NULL;
    }

  fp->header = ( bam_header_t * ) fp->modern_header;
  fp->type = mode != NULL && mode[0] == 'r' && mode[1] == 'b' ? 1 : 2;
  return fp;
}

void samclose ( samfile_t *fp )
{
  if ( fp == NULL )
    {
      return;
    }

  if ( fp->handle != NULL )
    {
      hts_close ( fp->handle );
    }

  if ( fp->modern_header != NULL )
    {
      sam_hdr_destroy ( fp->modern_header );
    }

  if ( fp->modern_record != NULL )
    {
      bam_destroy1 ( fp->modern_record );
    }

  free ( fp->line );
  free ( fp );
}

int samread ( samfile_t *fp, bam1_t *b )
{
  modern_kstring_t line = { 0, 0, NULL };
  unsigned int flag, qual;
  int status;

  status = modern_sam_read1 ( fp->handle, fp->modern_header, fp->modern_record );

  if ( status < 0 )
    {
      return status;
    }

  if ( sam_format1 ( fp->modern_header, fp->modern_record, &line ) < 0 )
    {
      free ( line.s );
      return -1;
    }

  free ( fp->line );
  fp->line = line.s;

  if ( sscanf ( fp->line, "%*s %u %*s %*s %u", &flag, &qual ) == 2 )
    {
      b->core.flag = ( uint16_t ) flag;
      b->core.qual = ( uint8_t ) qual;
    }

  return status;
}

char *bam_format1_core_legacy ( samfile_t *fp, const bam1_t *b )
{
  ( void ) b;
  return fp->line == NULL ? NULL : strdup ( fp->line );
}
