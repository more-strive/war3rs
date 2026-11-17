
void FUN_6f41b140(undefined4 param_1,int param_2)

{
  int *piVar1;
  int iVar2;
  int iVar3;
  int *piVar4;
  int *in_ECX;
  undefined4 uVar5;
  undefined4 *puVar6;
  undefined4 *puVar7;
  undefined4 uVar8;
  undefined4 uVar9;
  undefined4 local_1c;
  undefined4 local_18;
  undefined4 local_14;
  undefined4 local_10;
  undefined4 local_c;
  undefined4 local_8;
  
  piVar1 = (int *)in_ECX[0xc];
  if (piVar1 == (int *)0x0) {
    piVar1 = (int *)FUN_6f038ae0();
  }
  iVar2 = FUN_6f3fa8a0();
  if ((iVar2 == 0) || (iVar3 = FUN_6f3e0f80(iVar2), iVar3 != 0)) {
    in_ECX[0x6f] = -1;
    in_ECX[0x6e] = -1;
    iVar2 = FUN_6f3f6ec0(0);
    if (iVar2 == 0) {
      return;
    }
    in_ECX[0x67] = 0;
    FUN_6f673b30();
    FUN_6f674f80((param_2 != 0) + 0xd0186,iVar2,&DAT_6fbb81d4,0);
    FUN_6f674f80(0xd0174,iVar2,&DAT_6fbe7270,0);
    FUN_6f6747f0(0xd0150);
  }
  else {
    iVar3 = FUN_6f03e3a0(&DAT_6fbe7270,iVar2 + 0x164,1);
    if ((iVar3 != 0) || (iVar3 = FUN_6f03bad0(0), iVar3 != 0)) {
      in_ECX[0x67] = 0;
      FUN_6f673ae0(0xd0032);
      FUN_6f3eda10(1);
      if (param_2 != 0) {
        return;
      }
      iVar2 = FUN_6f651900(0,0);
      if (iVar2 == 0) {
        return;
      }
      iVar2 = FUN_6f66a830(0,0);
      if (iVar2 != 0) {
        return;
      }
      piVar4 = (int *)FUN_6f3f8560();
      if (piVar4 == (int *)0x0) {
        piVar4 = (int *)FUN_6f3f9000();
      }
      iVar2 = (**(code **)(*in_ECX + 0x2fc))(0xd0032,piVar4);
      if (iVar2 != 0) {
        return;
      }
      puVar7 = &local_1c;
      (**(code **)(*piVar4 + 0xb8))(puVar7);
      FUN_6f03b720(puVar7);
      local_10 = local_1c;
      local_c = local_18;
      uVar9 = 0;
      local_8 = local_14;
      puVar7 = &local_c;
      uVar8 = 0;
      puVar6 = &local_10;
      uVar5 = 0;
      (**(code **)(*piVar1 + 0xec))(0,piVar4,puVar6,puVar7,0,0);
      uVar5 = FUN_6f67e640(uVar5,piVar4,puVar6,puVar7,uVar8,uVar9);
      FUN_6f675d60(uVar5);
      return;
    }
    iVar3 = FUN_6f651900(0,0);
    if (iVar3 == 0) {
      return;
    }
    FUN_6f674f80(0xd0174,iVar2,&DAT_6fbe7270,0);
    in_ECX[0x67] = in_ECX[0x67] + 1;
    if (1 < in_ECX[0x67]) {
      in_ECX[0x67] = 0;
      in_ECX[0x68] = in_ECX[0x68] + 1;
      if (in_ECX[0x68] < 0x1e) {
        FUN_6f674c50(0xd0167,5000);
      }
    }
  }
  FUN_6f675070(5);
  piVar1[0x17] = piVar1[0x17] | 2;
  FUN_6f3d81f0();
  return;
}

