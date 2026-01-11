import { Context, Pda, PublicKey } from '@trezoaplex-foundation/umi';
import { publicKey } from '@trezoaplex-foundation/umi/serializers';
import { TPL_BUBBLEGUM_PROGRAM_ID } from '../generated';

export function findMintAuthorityPda(
  context: Pick<Context, 'programs' | 'eddsa'>,
  seeds: { mint: PublicKey }
): Pda {
  const programId = context.programs.getPublicKey(
    'tplBubblegum',
    TPL_BUBBLEGUM_PROGRAM_ID
  );
  return context.eddsa.findPda(programId, [publicKey().serialize(seeds.mint)]);
}
