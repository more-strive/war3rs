
void FUN_6f3ebc50(int param_1)

{
  int iVar1;
  int iVar2;
  undefined4 uVar3;
  float *pfVar4;
  int in_ECX;
  int iVar5;
  undefined1 local_28 [4];
  undefined1 local_24 [4];
  undefined1 local_20 [4];
  undefined1 local_1c [4];
  float local_18;
  float local_14;
  float local_10;
  float local_c;
  float local_8;
  
  iVar1 = param_1;
  FUN_6f3f7410(local_1c,*(undefined4 *)(in_ECX + 0x50));
  FUN_6f3f7470(local_28,*(undefined4 *)(in_ECX + 0x50));
  if ((param_1 != 0) && (iVar2 = FUN_6f037350(), iVar2 != 0)) {
    iVar5 = 0;
    if (*(int *)(iVar2 + 0xc) == 0x2b61676c) {
      iVar5 = iVar2;
    }
    if (iVar5 != 0) {
      *(undefined4 *)(in_ECX + 0x144) = *(undefined4 *)(iVar5 + 0x14);
      *(undefined4 *)(in_ECX + 0x148) = *(undefined4 *)(iVar5 + 0x18);
      goto LAB_6f3ebcc3;
    }
  }
  *(undefined4 *)(in_ECX + 0x148) = 0xffffffff;
  *(undefined4 *)(in_ECX + 0x144) = 0xffffffff;
LAB_6f3ebcc3:
  param_1 = *(int *)(in_ECX + 0x30);
  if (param_1 == 0) {
    param_1 = FUN_6f038ae0();
  }
  FUN_6f6a44e0();
  FUN_6f053b90();
  FUN_6f6a52b0();
  FUN_6f053b90();
  FUN_6f0527e0(local_20);
  FUN_6f0527e0(local_24);
  FUN_6f6a5f50();
  uVar3 = FUN_6f053b90();
  FUN_6f0527e0(uVar3);
  if (local_8 < DAT_6fbe7678) {
    local_8 = DAT_6fbe7678;
  }
  FUN_6f668890();
  if (((local_c <= DAT_6fbb81d4) || (iVar2 = FUN_6f039860(), 0 < iVar2 / 10)) &&
     ((local_10 <= DAT_6fbb81d4 || (iVar2 = FUN_6f039860(), 0 < iVar2 / 10)))) {
    local_14 = DAT_6fbe767c;
    local_18 = DAT_6fbe767c;
    if (DAT_6fbb81d4 < local_c) {
      pfVar4 = (float *)FUN_6f052af0(&local_c);
      local_14 = *pfVar4;
      FUN_6f23db10(0xffffffff,0,0,0);
      FUN_6f043700(&local_14,0xd01d0,in_ECX,1,0);
    }
    if (DAT_6fbb81d4 < local_10) {
      pfVar4 = (float *)FUN_6f052af0(&local_10);
      local_18 = *pfVar4;
      FUN_6f23db50(0xffffffff,0,0,0);
      FUN_6f043700(&local_18,0xd01d1,in_ECX,1,0);
    }
    if ((DAT_6fbe767c <= local_14) && (DAT_6fbe767c <= local_18)) {
      FUN_6f043700(&DAT_6fbe767c,0xd01c1,in_ECX,1,0);
    }
    *(uint *)(iVar1 + 0x20) = *(uint *)(iVar1 + 0x20) | 0x800;
    FUN_6f043700(&local_8,0xd01da,in_ECX,0,0);
    FUN_6f418ee0(param_1,&DAT_6fbb81d4,&DAT_6fbb81d4);
  }
  return;
}

