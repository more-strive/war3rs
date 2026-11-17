
uint FUN_6f17a710(void)

{
  uint *in_ECX;
  uint uVar1;
  uint uVar2;
  int iVar3;
  
  uVar2 = 0x7fed7fed;
  iVar3 = -0x11111112;
  for (uVar1 = *in_ECX; uVar1 != 0; uVar1 = uVar1 >> 8) {
    uVar2 = uVar2 + iVar3 ^
            *(int *)(&DAT_6f964420 + ((uVar1 & 0xff) >> 4) * 4) -
            *(int *)(&DAT_6f964420 + (uVar1 & 0xf) * 4);
    iVar3 = uVar2 + 3 + iVar3 * 0x21 + (uVar1 & 0xff);
  }
  return uVar2;
}

