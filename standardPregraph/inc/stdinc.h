/*
 * inc/stdinc.h
 *
 * Copyright (c) 2008-2016 Ruibang Luo <aquaskyline.com>.
 *
 * This file is part of SOAPdenovo.
 *
 * SOAPdenovo is free software: you can redistribute it and/or modify
 * it under the terms of the GNU General Public License as published by
 * the Free Software Foundation, either version 3 of the License, or
 * (at your option) any later version.
 *
 * SOAPdenovo is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 * GNU General Public License for more details.
 *
 * You should have received a copy of the GNU General Public License
 * along with SOAPdenovo.  If not, see <http://www.gnu.org/licenses/>.
 *
 */

#include <limits.h>
#include <stdio.h>
#include <math.h>
#include <unistd.h>
#include <string.h>
#include <stdlib.h>
#include <time.h>
#include <pthread.h>
#include "def.h"
#include "types.h"
#include <aio.h>
#include <errno.h>

#ifdef __APPLE__
static inline int soapdenovo_aio_read ( struct aiocb *cb )
{
  ( void ) cb;
  return 0;
}

static inline int soapdenovo_aio_suspend ( const struct aiocb *const list[], int n, const struct timespec *timeout )
{
  ( void ) list;
  ( void ) n;
  ( void ) timeout;
  return 0;
}

static inline ssize_t soapdenovo_aio_return ( struct aiocb *cb )
{
  size_t total = 0;

  while ( total < cb->aio_nbytes )
    {
      ssize_t count = read ( cb->aio_fildes, ( char * ) cb->aio_buf + total, cb->aio_nbytes - total );

      if ( count > 0 )
        {
          total += ( size_t ) count;
        }
      else if ( count == 0 )
        {
          break;
        }
      else if ( errno != EINTR )
        {
          return -1;
        }
    }

  return ( ssize_t ) total;
}

#define aio_read soapdenovo_aio_read
#define aio_suspend soapdenovo_aio_suspend
#define aio_return soapdenovo_aio_return
#endif
