
undefined4 FUN_6f1137c0(undefined4 param_1,undefined4 param_2)

{
  float *pfVar1;
  int iVar2;
  int in_ECX;
  float local_8;
  
  FUN_6f053660(param_1);
  pfVar1 = (float *)FUN_6f0527e0(&DAT_6fb593e8);
  if (*pfVar1 < local_8) {
    FUN_6f114f30();
    return 0;
  }
  if (*(int *)(in_ECX + 0x74) != 0) {
    FUN_6f114f30();
    FUN_6f1125b0(param_1,param_2);
    return 0;
  }
  if (*(int *)(in_ECX + 0x78) != 0) {
    iVar2 = FUN_6f112460(1,&param_2);
    if ((iVar2 == 0) && (*(uint *)(in_ECX + 0x94) < 0x14)) {
      *(undefined4 *)(in_ECX + 0x94) = 0x14;
    }
    *(undefined4 *)(in_ECX + 0x74) = 0xffffffff;
    return 2;
  }
  return 4;
}

