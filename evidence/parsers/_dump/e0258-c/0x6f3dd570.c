
void FUN_6f3dd570(void)

{
  uint uVar1;
  int iVar2;
  float *pfVar3;
  int in_ECX;
  float local_c;
  undefined4 local_8;
  
  FUN_6f3dd6c0();
  if ((*(uint *)(in_ECX + 0x20) & 0x8000) != 0) {
    *(uint *)(in_ECX + 0x20) = *(uint *)(in_ECX + 0x20) & 0xffff7fff;
    iVar2 = *(int *)(in_ECX + 0x30);
    if (iVar2 == 0) {
      iVar2 = FUN_6f038ae0();
    }
    *(uint *)(iVar2 + 0x280) = *(uint *)(iVar2 + 0x280) & 0xffffff7f;
    iVar2 = FUN_6f3f8560();
    if (iVar2 == 0) {
      return;
    }
    iVar2 = FUN_6f46f440(0x41676c64,0,0,1,1);
    if (iVar2 == 0) {
      return;
    }
    iVar2 = *(int *)(in_ECX + 0x30);
    uVar1 = *(uint *)(in_ECX + 0x20);
    if (iVar2 == 0) {
      iVar2 = FUN_6f038ae0();
    }
    FUN_6f5d6f00(iVar2,uVar1 >> 2 & 1);
  }
  iVar2 = *(int *)(in_ECX + 0x30);
  if (iVar2 == 0) {
    iVar2 = FUN_6f038ae0();
  }
  if (*(int *)(iVar2 + 0x1ec) != 0) {
    local_8 = DAT_6fbb81d4;
    local_c = *(float *)(in_ECX + 0x21c);
    pfVar3 = (float *)FUN_6f0528b0(&local_8);
    local_c = ABS(*pfVar3);
    if (DAT_6fb59398 <= local_c) {
      local_c = -*(float *)(in_ECX + 0x21c);
      FUN_6f5de0a0(&local_c);
    }
  }
  (*(code *)**(undefined4 **)(in_ECX + 0x218))(&DAT_6fbb81d4,1);
  (*(code *)**(undefined4 **)(in_ECX + 0x228))(&DAT_6fbb81d4,1);
  (*(code *)**(undefined4 **)(in_ECX + 0x220))(&DAT_6fbb81d4,1);
  FUN_6f0434f0();
  return;
}

