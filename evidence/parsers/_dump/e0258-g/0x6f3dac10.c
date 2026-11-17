
void FUN_6f3dac10(int *param_1)

{
  undefined1 uVar1;
  int iVar2;
  int iVar3;
  int *piVar4;
  undefined4 uVar5;
  undefined1 *puVar6;
  int in_ECX;
  undefined4 *puVar7;
  undefined1 *puVar8;
  undefined1 *puVar9;
  undefined4 uVar10;
  undefined4 uVar11;
  undefined4 uVar12;
  undefined4 uVar13;
  undefined4 local_48;
  undefined4 local_44;
  undefined4 local_40;
  undefined4 local_3c;
  undefined4 local_38;
  undefined4 local_34;
  undefined4 local_30;
  undefined4 local_2c;
  undefined4 local_28;
  undefined1 local_20 [8];
  int local_18;
  undefined1 local_14 [4];
  undefined1 local_10 [4];
  undefined1 local_c [4];
  undefined1 local_8 [4];
  
  iVar2 = FUN_6f668890();
  iVar3 = FUN_6f3dc700(iVar2,param_1);
  if (iVar3 == 0) {
    iVar3 = FUN_6f3fc4e0(iVar2,param_1[0xc]);
    if (iVar3 != 0) {
      piVar4 = *(int **)(in_ECX + 0x30);
      if (piVar4 == (int *)0x0) {
        piVar4 = (int *)FUN_6f038ae0();
      }
      puVar7 = &local_48;
      (**(code **)(*piVar4 + 0xb8))(puVar7);
      FUN_6f03b720(puVar7);
      uVar13 = 1;
      uVar12 = 1;
      local_30 = local_48;
      uVar11 = 0;
      local_2c = local_44;
      uVar10 = 0;
      local_28 = local_40;
      uVar5 = FUN_6f3f8250(0,0,1,1);
      local_18 = FUN_6f46f440(uVar5,uVar10,uVar11,uVar12,uVar13);
      puVar7 = (undefined4 *)0x0;
      local_34 = 0;
      local_38 = 0;
      local_3c = 0;
      if (local_18 != 0) {
        iVar3 = FUN_6f3f9f00(&local_3c);
        puVar7 = &local_3c;
        if (iVar3 == 0) {
          puVar7 = (undefined4 *)0x0;
        }
      }
      iVar3 = FUN_6f650cb0(&local_30,puVar7,0);
      (**(code **)(*param_1 + 0x180))
                (&local_30,&local_2c,iVar3 == 0,1,0xffffffff,0,0,0,0xffffffff,0);
      uVar11 = 0;
      uVar10 = 0;
      uVar5 = 0;
      iVar3 = FUN_6f3fb060(0,0,0);
      FUN_6f23db10(-iVar3,uVar5,uVar10,uVar11);
      uVar11 = 0;
      uVar10 = 0;
      uVar5 = 0;
      iVar3 = FUN_6f404740(0,0,0);
      FUN_6f23db50(-iVar3,uVar5,uVar10,uVar11);
      FUN_6f24bec0(param_1);
      iVar3 = FUN_6f02a380(0);
      if (iVar3 == 0) {
        FUN_6f02a4b0("HeroAwakenManaFactor",0);
        FUN_6f03ae60(local_10);
        puVar6 = (undefined1 *)FUN_6f0527e0(local_c);
      }
      else {
        FUN_6f67cec0();
        puVar6 = local_8;
      }
      FUN_6f02a4b0("HeroAwakenLifeFactor",0);
      uVar1 = *(undefined1 *)(iVar2 + 0x30);
      puVar9 = local_14;
      uVar10 = 0x502;
      puVar8 = local_20;
      (**(code **)(*param_1 + 0x130))(puVar8,puVar9,puVar6,0x502,1);
      uVar5 = FUN_6f0527e0(puVar8);
      FUN_6f677ef0(uVar1,uVar5,puVar9,puVar6,uVar10);
      FUN_6f419c90(param_1);
      FUN_6f35a010(0,1,0);
      FUN_6f67fa80(0);
      FUN_6f673710();
      if (local_18 != 0) {
        FUN_6f40bfe0(param_1);
      }
      FUN_6f65ce20();
      FUN_6f3e4860();
    }
  }
  return;
}

