import { UmiPlugin } from '@trezoaplex-foundation/umi';
import { dasApi } from '@trezoaplex-foundation/digital-asset-standard-api';
import { splAccountCompression } from '@trezoaplex-foundation/spl-account-compression';
import { createMplBubblegumProgram } from './generated';

export const tplBubblegum = (): UmiPlugin => ({
  install(umi) {
    umi.use(dasApi()).use(splAccountCompression());
    umi.programs.add(createMplBubblegumProgram(), false);
  },
});
